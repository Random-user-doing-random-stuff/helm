use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_server_url")]
    pub server_url: String,

    /// gRPC mode. When `insecure = true`, plain HTTP/2 + headers identify
    /// the device (dev/CI only). When false, mTLS is used.
    #[serde(default)]
    pub insecure: bool,

    /// In insecure mode, the tenant slug used by the agent.
    #[serde(default = "default_tenant")]
    pub tenant: String,

    /// Hostname the device advertises. Defaults to the OS hostname.
    #[serde(default)]
    pub hostname: Option<String>,

    #[serde(default = "default_buffer_path")]
    pub buffer_path: PathBuf,

    #[serde(default = "default_cert_path")]
    pub cert_path: PathBuf,
    #[serde(default = "default_key_path")]
    pub key_path: PathBuf,
    #[serde(default = "default_ca_bundle_path")]
    pub ca_bundle_path: PathBuf,

    /// Directory of pre-approved scripts the agent may run via `run_script`.
    /// A command carries only a SHA-256; the agent runs the matching file from
    /// here — code is never shipped over the wire.
    #[serde(default = "default_scripts_dir")]
    pub scripts_dir: PathBuf,

    /// Optional bootstrap path: present only on first boot.
    pub enrollment_token_path: Option<PathBuf>,

    #[serde(default = "default_sample_interval")]
    pub sample_interval_seconds: u64,

    /// Reserved: will gate buffer growth in a future commit.
    #[serde(default = "default_buffer_cap")]
    #[allow(dead_code)]
    pub buffer_cap_mb: u64,
}

fn default_server_url() -> String {
    "http://localhost:50051".into()
}
fn default_tenant() -> String {
    "dev".into()
}
fn default_buffer_path() -> PathBuf {
    "./agent-data/buffer.db".into()
}
fn default_cert_path() -> PathBuf {
    "./agent-data/agent.crt".into()
}
fn default_key_path() -> PathBuf {
    "./agent-data/agent.key".into()
}
fn default_ca_bundle_path() -> PathBuf {
    "./agent-data/ca.crt".into()
}
fn default_scripts_dir() -> PathBuf {
    "/etc/fleet/scripts".into()
}
fn default_sample_interval() -> u64 {
    5
}
fn default_buffer_cap() -> u64 {
    100
}

pub fn load(path: Option<&std::path::Path>) -> anyhow::Result<Config> {
    let mut builder = ::config::Config::builder();
    if let Some(p) = path {
        builder = builder.add_source(::config::File::from(p.to_path_buf()).required(false));
    } else {
        // Auto-discover ./agent.toml or /etc/helm/agent.toml; both optional.
        builder = builder
            .add_source(::config::File::with_name("agent").required(false))
            .add_source(::config::File::with_name("/etc/helm/agent").required(false));
    }
    builder = builder.add_source(::config::Environment::with_prefix("HELM_AGENT").separator("__"));

    let cfg = builder.build()?;
    let mut c: Config = cfg.try_deserialize().unwrap_or_else(|e| {
        tracing::warn!(error = %e, "agent config parse failed; using dev defaults");
        Config::dev_defaults()
    });

    if c.hostname.is_none() {
        c.hostname = Some(detect_hostname());
    }
    Ok(c)
}

impl Config {
    fn dev_defaults() -> Self {
        Self {
            server_url: default_server_url(),
            insecure: false,
            tenant: default_tenant(),
            hostname: None,
            buffer_path: default_buffer_path(),
            cert_path: default_cert_path(),
            key_path: default_key_path(),
            ca_bundle_path: default_ca_bundle_path(),
            scripts_dir: default_scripts_dir(),
            enrollment_token_path: None,
            sample_interval_seconds: default_sample_interval(),
            buffer_cap_mb: default_buffer_cap(),
        }
    }
}

fn detect_hostname() -> String {
    // Ask the OS first. `$HOSTNAME` is a bash shell variable that is NOT
    // exported to child processes, so under systemd (which starts services
    // with a near-empty environment) it's absent and we used to fall through
    // to the literal "unknown-host". `sysinfo::System::host_name()` reads the
    // real kernel hostname cross-platform. Env vars remain a last-ditch
    // fallback for the rare host where sysinfo can't resolve it.
    sysinfo::System::host_name()
        .filter(|h| !h.trim().is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown-host".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_hostname_resolves_a_real_name() {
        // On any normal dev/CI box sysinfo resolves the kernel hostname, so we
        // must NOT get the fallback sentinel. (Guards the systemd regression:
        // the old env-only path returned "unknown-host" under an empty env.)
        let h = detect_hostname();
        assert!(!h.is_empty());
        assert_ne!(
            h, "unknown-host",
            "should resolve a real hostname via sysinfo"
        );
    }
}
