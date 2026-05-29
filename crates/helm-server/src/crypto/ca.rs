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

    /// Issue a fresh leaf identity for the gRPC server itself (the cert it
    /// presents to agents during the mTLS handshake), signed by this CA.
    /// `sans` are the names/IPs agents will connect to (e.g. "localhost",
    /// "127.0.0.1", a tailnet hostname). Returns `(cert_pem, key_pem)`.
    pub fn issue_server_identity(
        &self,
        sans: &[String],
        validity_days: u32,
    ) -> anyhow::Result<(String, String)> {
        let mut params = CertificateParams::new(sans.to_vec())?;
        params.is_ca = IsCa::NoCa;
        params.not_before = OffsetDateTime::now_utc() - Duration::hours(1);
        params.not_after = OffsetDateTime::now_utc() + Duration::days(validity_days as i64);
        let key = KeyPair::generate()?;
        let cert = params.signed_by(&key, &self.issuer)?;
        Ok((cert.pem(), key.serialize_pem()))
    }
}

fn make_ca_params() -> Result<CertificateParams, rcgen::Error> {
    let mut params = CertificateParams::new(vec![CA_CN.into()])?;
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.not_before = OffsetDateTime::now_utc() - Duration::hours(1);
    params.not_after = OffsetDateTime::now_utc() + Duration::days(3650);
    Ok(params)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcgen::{CertificateParams, KeyPair};

    fn tmp_dir() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("helm-ca-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn generate_persists_cert_and_key() {
        let d = tmp_dir();
        let cert = d.join("ca.crt");
        let key = d.join("ca.key");
        let _ = Ca::load_or_generate(&cert, &key).unwrap();
        assert!(cert.exists() && key.exists());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn reload_yields_same_cert_pem() {
        let d = tmp_dir();
        let cert = d.join("ca.crt");
        let key = d.join("ca.key");
        let first = Ca::load_or_generate(&cert, &key).unwrap();
        let pem_before = first.cert_pem.clone();
        drop(first);
        let second = Ca::load_or_generate(&cert, &key).unwrap();
        assert_eq!(pem_before, second.cert_pem);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn issues_a_distinct_server_leaf_each_time() {
        let d = tmp_dir();
        let ca = Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap();

        let sans = vec!["localhost".to_string(), "127.0.0.1".to_string()];
        let (cert, key) = ca.issue_server_identity(&sans, 825).unwrap();

        assert!(cert.contains("BEGIN CERTIFICATE") && cert.contains("END CERTIFICATE"));
        assert!(key.contains("PRIVATE KEY"));
        // It's a leaf, not the CA's own self-signed cert.
        assert_ne!(cert, ca.cert_pem);

        // A second issuance mints a fresh keypair (no key reuse across leaves).
        let (cert2, key2) = ca.issue_server_identity(&sans, 825).unwrap();
        assert_ne!(key, key2);
        assert_ne!(cert, cert2);

        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn signs_a_csr_into_a_valid_pem() {
        let d = tmp_dir();
        let ca = Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap();

        // Build a CSR for "agent-1".
        let kp = KeyPair::generate().unwrap();
        let params = CertificateParams::new(vec!["agent-1".into()]).unwrap();
        let csr_pem = params.serialize_request(&kp).unwrap().pem().unwrap();

        let signed = ca.sign_csr(&csr_pem, 90).unwrap();
        assert!(signed.contains("BEGIN CERTIFICATE"));
        assert!(signed.contains("END CERTIFICATE"));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn rejects_garbage_csr() {
        let d = tmp_dir();
        let ca = Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap();
        assert!(ca.sign_csr("not a csr", 90).is_err());
        std::fs::remove_dir_all(&d).ok();
    }
}
