//! First-boot enrollment: generate keypair, send CSR, save returned cert.

use crate::config::Config;
use helm_proto::v1::{agent_service_client::AgentServiceClient, EnrollRequest};
use rcgen::{CertificateParams, KeyPair};
use tonic::transport::Channel;

pub async fn enroll(cfg: &Config) -> anyhow::Result<()> {
    let token = std::fs::read_to_string(
        cfg.enrollment_token_path
            .as_ref()
            .expect("checked by caller"),
    )?
    .trim()
    .to_string();

    let hostname = cfg
        .hostname
        .clone()
        .unwrap_or_else(|| "unknown-host".into());

    // Generate keypair + CSR.
    let key = KeyPair::generate()?;
    let params = CertificateParams::new(vec![hostname.clone()])?;
    let csr = params.serialize_request(&key)?;

    if let Some(parent) = cfg.key_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&cfg.key_path, key.serialize_pem())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&cfg.key_path, std::fs::Permissions::from_mode(0o600));
    }

    // Connect to server (no client cert on enrollment).
    let channel = Channel::from_shared(cfg.server_url.clone())?
        .connect()
        .await?;
    let mut client = AgentServiceClient::new(channel);

    let req = EnrollRequest {
        enrollment_token: token,
        hostname,
        arch: std::env::consts::ARCH.into(),
        os_name: std::env::consts::OS.into(),
        os_version: String::new(),
        kernel_version: String::new(),
        model: String::new(),
        serial_number: String::new(),
        mac_address: String::new(),
        agent_version: env!("CARGO_PKG_VERSION").into(),
        csr_pem: csr.pem()?.into_bytes(),
    };

    let resp = client.enroll(req).await?.into_inner();

    std::fs::write(&cfg.cert_path, &resp.cert_pem)?;
    std::fs::write(&cfg.ca_bundle_path, &resp.ca_bundle_pem)?;

    if let Some(token_path) = &cfg.enrollment_token_path {
        let _ = std::fs::remove_file(token_path);
    }

    tracing::info!(
        device_id = %resp.device_id,
        cert_valid_for_seconds = resp.valid_for_seconds,
        "enrollment successful"
    );
    Ok(())
}
