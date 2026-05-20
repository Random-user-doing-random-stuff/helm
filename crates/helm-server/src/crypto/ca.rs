//! In-process CA. For production, swap for step-ca or similar.

use rcgen::{
    BasicConstraints, CertificateParams, CertificateSigningRequestParams, IsCa, Issuer, KeyPair,
};
use std::path::Path;
use time::{Duration, OffsetDateTime};

const CA_CN: &str = "Helm Internal CA";

pub struct Ca {
    /// PEM-encoded CA cert. Sent to agents as the trust bundle.
    pub cert_pem: String,
    /// Used to sign agent CSRs. Stored as `Issuer` for the rcgen 0.14 API.
    issuer: Issuer<'static, KeyPair>,
}

impl Ca {
    /// Load existing CA from disk, or generate a new one and persist it.
    pub fn load_or_generate(cert_path: &Path, key_path: &Path) -> anyhow::Result<Self> {
        if cert_path.exists() && key_path.exists() {
            Self::load(cert_path, key_path)
        } else {
            Self::generate(cert_path, key_path)
        }
    }

    fn load(cert_path: &Path, key_path: &Path) -> anyhow::Result<Self> {
        let cert_pem = std::fs::read_to_string(cert_path)?;
        let key_pem = std::fs::read_to_string(key_path)?;
        let key = KeyPair::from_pem(&key_pem)?;

        // Reconstruct CA params with the same fixed CN we used at generation.
        // We don't try to round-trip every field — only the bits Issuer needs
        // to sign new CSRs are relevant.
        let params = make_ca_params()?;
        let issuer = Issuer::new(params, key);

        Ok(Self { cert_pem, issuer })
    }

    fn generate(cert_path: &Path, key_path: &Path) -> anyhow::Result<Self> {
        let params = make_ca_params()?;
        let key = KeyPair::generate()?;
        let cert = params.self_signed(&key)?;
        let cert_pem = cert.pem();
        let key_pem = key.serialize_pem();

        if let Some(parent) = cert_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(cert_path, &cert_pem)?;
        std::fs::write(key_path, &key_pem)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(key_path, std::fs::Permissions::from_mode(0o600));
        }

        tracing::warn!(
            cert = %cert_path.display(),
            "generated a new CA — back this up; losing it means re-enrolling every device"
        );

        let issuer = Issuer::new(make_ca_params()?, key);
        Ok(Self { cert_pem, issuer })
    }

    /// Sign a CSR with the given validity. Returns the signed cert PEM.
    pub fn sign_csr(&self, csr_pem: &str, validity_days: u32) -> anyhow::Result<String> {
        let mut csr = CertificateSigningRequestParams::from_pem(csr_pem)?;
        csr.params.not_before = OffsetDateTime::now_utc() - Duration::hours(1);
        csr.params.not_after = OffsetDateTime::now_utc() + Duration::days(validity_days as i64);
        let signed = csr.signed_by(&self.issuer)?;
        Ok(signed.pem())
    }
}

fn make_ca_params() -> Result<CertificateParams, rcgen::Error> {
    let mut params = CertificateParams::new(vec![CA_CN.into()])?;
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.not_before = OffsetDateTime::now_utc() - Duration::hours(1);
    params.not_after = OffsetDateTime::now_utc() + Duration::days(3650);
    Ok(params)
}
