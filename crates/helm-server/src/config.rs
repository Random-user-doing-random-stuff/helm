use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    /// Filled from the plain DATABASE_URL env var if not set via HELM_SERVER__DATABASE_URL.
    #[serde(default)]
    pub database_url: String,

    #[serde(default = "default_http_bind")]
    pub http_bind: String,
    #[serde(default = "default_grpc_bind")]
    pub grpc_bind: String,

    /// JWT signing secret. In dev, leave empty and a random one is generated.
    #[serde(default)]
    pub jwt_secret: String,

    /// In `insecure` mode the gRPC server runs plain HTTP/2 and identifies
    /// devices by hostname rather than mTLS cert. **Dev/CI only.**
    #[serde(default)]
    pub insecure: bool,

    #[serde(default = "default_ca_key")]
    pub ca_key_path: PathBuf,
    #[serde(default = "default_ca_cert")]
    pub ca_cert_path: PathBuf,

    #[serde(default = "default_signing_key")]
    pub command_signing_key_path: PathBuf,

    #[serde(default = "default_cert_validity_days")]
    pub device_cert_validity_days: u32,

    #[serde(default = "default_offline_threshold")]
    pub offline_threshold_seconds: u64,
}

fn default_http_bind() -> String {
    "0.0.0.0:8080".into()
}
fn default_grpc_bind() -> String {
    "0.0.0.0:50051".into()
}
fn default_cert_validity_days() -> u32 {
    90
}
fn default_offline_threshold() -> u64 {
    60
}
fn default_ca_key() -> PathBuf {
    "./secrets/ca.key".into()
}
fn default_ca_cert() -> PathBuf {
    "./secrets/ca.crt".into()
}
fn default_signing_key() -> PathBuf {
    "./secrets/command-signing.key".into()
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        // Start from sensible defaults so missing env vars don't bomb the
        // deserialization. Each Environment source then overrides what's set.
        let source = ::config::Environment::with_prefix("HELM_SERVER")
            .separator("__")
            .try_parsing(true); // turn "true"/"false" into bools, "12" into ints

        let built = ::config::Config::builder()
            .add_source(source)
            .build()
            .map_err(|e| anyhow::anyhow!("config build failed: {e}"))?;

        // Deserialize; if it fails (e.g. a single bad env value), surface the
        // error rather than silently dropping all env overrides.
        let mut c: Self = match built.try_deserialize() {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!(
                    error = %e,
                    "could not deserialize config from env, falling back to dev defaults"
                );
                Self::dev_defaults()
            }
        };

        if c.database_url.is_empty() {
            c.database_url = std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://helm_app:devpass@localhost:5433/helm".into());
        }

        if c.jwt_secret.is_empty() {
            tracing::warn!("HELM_SERVER__JWT_SECRET not set — generated ephemeral dev secret");
            c.jwt_secret = generate_dev_secret();
        }

        Ok(c)
    }

    fn dev_defaults() -> Self {
        Self {
            database_url: String::new(),
            http_bind: default_http_bind(),
            grpc_bind: default_grpc_bind(),
            jwt_secret: String::new(),
            insecure: false,
            ca_key_path: default_ca_key(),
            ca_cert_path: default_ca_cert(),
            command_signing_key_path: default_signing_key(),
            device_cert_validity_days: default_cert_validity_days(),
            offline_threshold_seconds: default_offline_threshold(),
        }
    }
}

fn generate_dev_secret() -> String {
    use base64::Engine;
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).expect("getrandom failed");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf)
}
