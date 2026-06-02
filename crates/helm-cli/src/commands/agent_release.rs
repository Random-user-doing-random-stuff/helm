//! `helmctl agent-release` — publish and list agent binaries for the
//! `update_agent` flow (ADR-0005).
//!
//! `push` computes the binary's sha256, signs the canonical manifest with the
//! command-signing key (the same Ed25519 key agents already trust for
//! commands), stores the bytes on disk content-addressed by hash, and records
//! the metadata + signature in `helm.agent_binaries`. The server later streams
//! those bytes to a device, which re-verifies the hash and signature before
//! swapping.

use clap::{Parser, Subcommand};
use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Parser)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,

    /// Database URL.
    #[arg(long, env = "DATABASE_URL", global = true, default_value = "")]
    pub database_url: String,
}

#[derive(Subcommand)]
pub enum Action {
    /// Upload an agent binary, sign its manifest, and record it.
    Push {
        /// Release version, e.g. 0.2.0 (must match the binary's reported version).
        #[arg(long)]
        version: String,
        /// Target triple the binary was built for, e.g. aarch64-unknown-linux-gnu.
        #[arg(long)]
        arch: String,
        /// Path to the compiled agent binary.
        #[arg(long)]
        bin: PathBuf,
        /// Directory the server serves binaries from (content-addressed by sha256).
        #[arg(
            long,
            env = "HELM_SERVER__AGENT_BINARIES_DIR",
            default_value = "./agent-binaries"
        )]
        dir: PathBuf,
        /// Command-signing key (hex-encoded 32-byte seed).
        #[arg(long, default_value = "./secrets/command-signing.key")]
        signing_key: PathBuf,
    },
    /// List published agent binaries.
    List,
    /// Remove a published agent binary (the DB row, and its on-disk file once
    /// nothing else references that hash).
    Rm {
        /// Version to remove.
        #[arg(long)]
        version: String,
        /// Target triple to remove.
        #[arg(long)]
        arch: String,
        #[arg(
            long,
            env = "HELM_SERVER__AGENT_BINARIES_DIR",
            default_value = "./agent-binaries"
        )]
        dir: PathBuf,
    },
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    if args.database_url.is_empty() {
        anyhow::bail!("set DATABASE_URL (or pass --database-url)");
    }
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&args.database_url)
        .await?;

    match args.action {
        Action::Push {
            version,
            arch,
            bin,
            dir,
            signing_key,
        } => push(&pool, &version, &arch, &bin, &dir, &signing_key).await,
        Action::List => list(&pool).await,
        Action::Rm { version, arch, dir } => rm(&pool, &version, &arch, &dir).await,
    }
}

async fn push(
    pool: &sqlx::PgPool,
    version: &str,
    arch: &str,
    bin: &std::path::Path,
    dir: &std::path::Path,
    signing_key: &std::path::Path,
) -> anyhow::Result<()> {
    let bytes =
        std::fs::read(bin).map_err(|e| anyhow::anyhow!("read binary {}: {e}", bin.display()))?;
    if bytes.is_empty() {
        anyhow::bail!("binary {} is empty", bin.display());
    }
    let size_bytes = bytes.len() as i64;
    let sha256_hex = hex::encode(Sha256::digest(&bytes));

    // Sign the canonical manifest with the command-signing key.
    let signer = load_signing_key(signing_key)?;
    let manifest = helm_core::protocol::canonical_manifest_bytes(
        version,
        arch,
        &sha256_hex,
        bytes.len() as u64,
    );
    let signature = signer.sign(&manifest).to_bytes().to_vec();

    // Store the bytes content-addressed by sha256, atomically (tmp + rename).
    std::fs::create_dir_all(dir)?;
    let dest = dir.join(&sha256_hex);
    if !dest.exists() {
        let tmp = dir.join(format!("{sha256_hex}.tmp"));
        std::fs::write(&tmp, &bytes)?;
        std::fs::rename(&tmp, &dest)?;
    }

    sqlx::query(
        r#"INSERT INTO helm.agent_binaries (version, arch, sha256, size_bytes, signature)
           VALUES ($1, $2, $3, $4, $5)
           ON CONFLICT (version, arch) DO UPDATE
               SET sha256 = EXCLUDED.sha256,
                   size_bytes = EXCLUDED.size_bytes,
                   signature = EXCLUDED.signature,
                   created_at = now()"#,
    )
    .bind(version)
    .bind(arch)
    .bind(&sha256_hex)
    .bind(size_bytes)
    .bind(&signature)
    .execute(pool)
    .await?;

    println!("Published agent {version} ({arch})");
    println!("  sha256 {sha256_hex}");
    println!("  size   {size_bytes} bytes");
    println!("  stored {}", dest.display());
    Ok(())
}

async fn list(pool: &sqlx::PgPool) -> anyhow::Result<()> {
    let rows: Vec<(String, String, String, i64, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        r#"SELECT version, arch, sha256, size_bytes, created_at
             FROM helm.agent_binaries
            ORDER BY created_at DESC"#,
    )
    .fetch_all(pool)
    .await?;

    if rows.is_empty() {
        println!("No agent binaries published yet.");
        return Ok(());
    }
    println!(
        "{:<12} {:<30} {:>10}  {:<12}  SHA256",
        "VERSION", "ARCH", "SIZE", "PUBLISHED"
    );
    for (version, arch, sha256, size, created) in rows {
        println!(
            "{version:<12} {arch:<30} {size:>10}  {:<12}  {}",
            created.format("%Y-%m-%d"),
            &sha256[..16.min(sha256.len())]
        );
    }
    Ok(())
}

async fn rm(
    pool: &sqlx::PgPool,
    version: &str,
    arch: &str,
    dir: &std::path::Path,
) -> anyhow::Result<()> {
    let sha256: Option<String> = sqlx::query_scalar(
        "DELETE FROM helm.agent_binaries WHERE version = $1 AND arch = $2 RETURNING sha256",
    )
    .bind(version)
    .bind(arch)
    .fetch_optional(pool)
    .await?;

    let Some(sha256) = sha256 else {
        println!("No agent binary {version} ({arch}) to remove.");
        return Ok(());
    };

    // Content-addressed: only delete the file if no other release shares it.
    let still_referenced: i64 =
        sqlx::query_scalar("SELECT count(*) FROM helm.agent_binaries WHERE sha256 = $1")
            .bind(&sha256)
            .fetch_one(pool)
            .await?;
    if still_referenced == 0 {
        let _ = std::fs::remove_file(dir.join(&sha256));
    }

    println!("Removed agent {version} ({arch})");
    Ok(())
}

fn load_signing_key(path: &std::path::Path) -> anyhow::Result<SigningKey> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("read signing key {}: {e}", path.display()))?;
    let bytes = hex::decode(raw.trim())?;
    if bytes.len() != 32 {
        anyhow::bail!("signing key must be 32 bytes, got {}", bytes.len());
    }
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&bytes);
    Ok(SigningKey::from_bytes(&seed))
}
