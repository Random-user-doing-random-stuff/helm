//! One-shot dev setup. Idempotent.
//!
//! 1. Wait for Postgres on DATABASE_URL.
//! 2. Run migrations.
//! 3. Generate ./secrets/ca.{key,crt} if missing.
//! 4. Generate ./secrets/jwt.secret if missing.
//! 5. Generate ./secrets/command-signing.key if missing.
//! 6. Write/refresh .env with sensible dev defaults.
//! 7. Seed dev tenant + admin user if DB is empty.

use base64::Engine;
use clap::Parser;
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use std::path::PathBuf;
use std::time::Duration;
use time::OffsetDateTime;

#[derive(Parser)]
pub struct Args {
    /// Connection URL used for migrations + seeding. Needs DDL perms.
    /// Defaults to the superuser from the bundled docker-compose.
    #[arg(
        long,
        env = "DATABASE_URL_MIGRATOR",
        default_value = "postgres://postgres:postgres@localhost:5433/helm"
    )]
    pub database_url_migrator: String,

    /// Connection URL the application server will use (low-priv role created
    /// by migration 0012).
    #[arg(
        long,
        env = "DATABASE_URL",
        default_value = "postgres://helm_app:devpass@localhost:5433/helm"
    )]
    pub database_url: String,

    /// Directory for generated secrets.
    #[arg(long, default_value = "./secrets")]
    pub secrets_dir: PathBuf,

    /// Migrations directory.
    #[arg(long, default_value = "./db/migrations")]
    pub migrations: PathBuf,

    /// Skip waiting for Postgres.
    #[arg(long)]
    pub no_wait: bool,
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    std::fs::create_dir_all(&args.secrets_dir)?;

    if !args.no_wait {
        wait_for_db(&args.database_url_migrator).await?;
    }

    println!("→ Running migrations…");
    run_migrations(&args.database_url_migrator, &args.migrations).await?;

    println!("→ Ensuring CA…");
    ensure_ca(&args.secrets_dir)?;

    println!("→ Ensuring server TLS identity…");
    ensure_server_cert(&args.secrets_dir)?;

    println!("→ Ensuring JWT secret…");
    let jwt_secret = ensure_random_secret(&args.secrets_dir.join("jwt.secret"))?;

    println!("→ Ensuring command signing key…");
    ensure_signing_key(&args.secrets_dir.join("command-signing.key"))?;

    println!("→ Writing .env…");
    write_dev_env(&args, &jwt_secret)?;

    println!("→ Seeding dev tenant + admin…");
    // Use the migrator URL: helm_app may not exist yet on a fresh DB if
    // migration 0012 hasn't fully landed (it does here, but using migrator is
    // simpler and seed needs INSERT on tenants/users which migrator has).
    seed_dev(&args.database_url_migrator).await?;

    println!();
    println!("✅ Helm is ready.");
    println!();
    println!("   Login:    admin@helm.local / admin");
    println!("   Server:   cargo run -p helm-server");
    println!("   Dashboard: pnpm --filter dashboard dev   (then open http://localhost:5173)");
    println!("   Fake fleet: cargo run -p helm-cli -- fake-fleet --count 10");
    println!();
    Ok(())
}

async fn wait_for_db(url: &str) -> anyhow::Result<()> {
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    print!("→ Waiting for Postgres…");
    loop {
        match sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(2))
            .connect(url)
            .await
        {
            Ok(pool) => {
                pool.close().await;
                println!(" up");
                return Ok(());
            }
            Err(_) if std::time::Instant::now() < deadline => {
                print!(".");
                use std::io::Write;
                let _ = std::io::stdout().flush();
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(e) => {
                println!();
                anyhow::bail!("Postgres unreachable after 60s: {e}");
            }
        }
    }
}

async fn run_migrations(url: &str, dir: &std::path::Path) -> anyhow::Result<()> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(url)
        .await?;
    sqlx::migrate::Migrator::new(dir.to_path_buf())
        .await?
        .run(&pool)
        .await?;
    Ok(())
}

fn ensure_ca(dir: &std::path::Path) -> anyhow::Result<()> {
    let cert_path = dir.join("ca.crt");
    let key_path = dir.join("ca.key");
    if cert_path.exists() && key_path.exists() {
        return Ok(());
    }

    let mut params = CertificateParams::new(vec!["Helm Internal CA".into()])?;
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.not_before = OffsetDateTime::now_utc() - time::Duration::hours(1);
    params.not_after = OffsetDateTime::now_utc() + time::Duration::days(3650);

    let key = KeyPair::generate()?;
    let cert = params.self_signed(&key)?;
    std::fs::write(&cert_path, cert.pem())?;
    std::fs::write(&key_path, key.serialize_pem())?;
    restrict_perms(&key_path);
    Ok(())
}

/// Issue the gRPC server's own leaf identity (presented to agents in the
/// mTLS handshake), signed by the CA we just ensured. Idempotent. Dev SANs
/// are localhost + 127.0.0.1; regenerate with your real host for prod — see
/// docs/runbooks/deploy.md.
fn ensure_server_cert(dir: &std::path::Path) -> anyhow::Result<()> {
    let cert_path = dir.join("server.crt");
    let key_path = dir.join("server.key");
    if cert_path.exists() && key_path.exists() {
        return Ok(());
    }

    // Reconstruct the CA issuer from the key on disk (same fixed CN as the
    // server's crypto::ca uses, so the issued cert's issuer field matches).
    let ca_key = KeyPair::from_pem(&std::fs::read_to_string(dir.join("ca.key"))?)?;
    let mut ca_params = CertificateParams::new(vec!["Helm Internal CA".into()])?;
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let issuer = Issuer::new(ca_params, ca_key);

    let mut params = CertificateParams::new(vec!["localhost".into(), "127.0.0.1".into()])?;
    params.is_ca = IsCa::NoCa;
    params.not_before = OffsetDateTime::now_utc() - time::Duration::hours(1);
    params.not_after = OffsetDateTime::now_utc() + time::Duration::days(825);

    let key = KeyPair::generate()?;
    let cert = params.signed_by(&key, &issuer)?;
    std::fs::write(&cert_path, cert.pem())?;
    std::fs::write(&key_path, key.serialize_pem())?;
    restrict_perms(&key_path);
    Ok(())
}

fn ensure_signing_key(path: &std::path::Path) -> anyhow::Result<()> {
    if path.exists() {
        return Ok(());
    }
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("getrandom: {e}"))?;
    std::fs::write(path, hex::encode(bytes))?;
    restrict_perms(path);
    Ok(())
}

fn ensure_random_secret(path: &std::path::Path) -> anyhow::Result<String> {
    if let Ok(existing) = std::fs::read_to_string(path) {
        let s = existing.trim().to_string();
        if !s.is_empty() {
            return Ok(s);
        }
    }
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|e| anyhow::anyhow!("getrandom: {e}"))?;
    let secret = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf);
    std::fs::write(path, &secret)?;
    restrict_perms(path);
    Ok(secret)
}

fn write_dev_env(args: &Args, jwt_secret: &str) -> anyhow::Result<()> {
    let env_path = std::path::Path::new(".env");
    if env_path.exists() {
        return Ok(()); // Don't clobber custom envs.
    }
    let secrets = args.secrets_dir.display();
    let contents = format!(
        "# Auto-generated by `helmctl bootstrap`. Edit freely.\n\
         DATABASE_URL={}\n\
         DATABASE_URL_MIGRATOR={}\n\
         HELM_SERVER__JWT_SECRET={jwt_secret}\n\
         HELM_SERVER__CA_KEY_PATH={secrets}/ca.key\n\
         HELM_SERVER__CA_CERT_PATH={secrets}/ca.crt\n\
         HELM_SERVER__TLS_CERT_PATH={secrets}/server.crt\n\
         HELM_SERVER__TLS_KEY_PATH={secrets}/server.key\n\
         HELM_SERVER__INSECURE=true\n\
         # The HELM_AGENT__* vars below are for running an agent on THIS machine\n\
         # (the local dev loop). A separate device (e.g. a Pi) does NOT read this\n\
         # file — it uses /etc/helm/agent.toml, where server_url must be this\n\
         # host's reachable address (its tailnet IP), not localhost. See\n\
         # docs/runbooks/deploy.md.\n\
         HELM_AGENT__SERVER_URL=http://localhost:50051\n\
         HELM_AGENT__INSECURE=true\n\
         RUST_LOG=info,helm_server=debug,helm_agent=debug\n",
        args.database_url, args.database_url_migrator
    );
    std::fs::write(env_path, contents)?;
    Ok(())
}

async fn seed_dev(url: &str) -> anyhow::Result<()> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(url)
        .await?;

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM helm.tenants")
        .fetch_one(&pool)
        .await?;
    if count > 0 {
        return Ok(());
    }

    use argon2::{
        password_hash::{PasswordHasher, SaltString},
        Argon2,
    };
    // Salt from the OS RNG directly (getrandom), like the rest of this file and
    // crate. Avoids `rand_core` 0.6's `OsRng`, whose `getrandom` feature isn't
    // guaranteed enabled in helm-cli's (lean) dependency subgraph — building
    // `cargo run -p helm-cli` standalone would otherwise fail to resolve it.
    let mut salt_bytes = [0u8; 16];
    getrandom::fill(&mut salt_bytes).map_err(|e| anyhow::anyhow!("getrandom: {e}"))?;
    let salt = SaltString::encode_b64(&salt_bytes).map_err(|e| anyhow::anyhow!("salt: {e}"))?;
    let pw_hash = Argon2::default()
        .hash_password(b"admin", &salt)
        .map_err(|e| anyhow::anyhow!("hash: {e}"))?
        .to_string();

    let mut tx = pool.begin().await?;
    let tenant_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO helm.tenants (slug, name, plan, max_devices)
              VALUES ('dev', 'Development', 'unlimited', 10000)
           RETURNING id"#,
    )
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"INSERT INTO helm.users (tenant_id, email, password_hash, full_name, role)
              VALUES ($1, 'admin@helm.local', $2, 'Dev Admin', 'owner')"#,
    )
    .bind(tenant_id)
    .bind(&pw_hash)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

fn restrict_perms(_path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(_path, std::fs::Permissions::from_mode(0o600));
    }
}
