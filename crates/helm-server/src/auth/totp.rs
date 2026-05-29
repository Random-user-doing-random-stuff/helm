//! TOTP enrollment + verification helpers.
//!
//! Storage shape: `helm.users.totp_secret BYTEA` stores the raw 20-byte
//! secret (HMAC-SHA1, RFC 6238). `helm.users.totp_enabled BOOLEAN` flips
//! to true only after the user proves possession of an authenticator by
//! submitting one valid code.

use totp_rs::{Algorithm, TOTP};

/// 20-byte secret = 160 bits, the RFC 6238 default.
const SECRET_LEN: usize = 20;
/// ±1 step of clock skew tolerated (so ~30s before/after).
const SKEW: u8 = 1;
const STEP_SECONDS: u64 = 30;
const DIGITS: usize = 6;
const ISSUER: &str = "Helm";

pub fn generate_secret() -> anyhow::Result<Vec<u8>> {
    let mut buf = vec![0u8; SECRET_LEN];
    getrandom::fill(&mut buf).map_err(|e| anyhow::anyhow!("getrandom: {e}"))?;
    Ok(buf)
}

fn build(secret: Vec<u8>, account: String) -> anyhow::Result<TOTP> {
    TOTP::new(
        Algorithm::SHA1,
        DIGITS,
        SKEW,
        STEP_SECONDS,
        secret,
        Some(ISSUER.into()),
        account,
    )
    .map_err(|e| anyhow::anyhow!("invalid totp params: {e}"))
}

pub fn provisioning_url(secret: &[u8], account: &str) -> anyhow::Result<String> {
    Ok(build(secret.to_vec(), account.into())?.get_url())
}

pub fn qr_base64_png(secret: &[u8], account: &str) -> anyhow::Result<String> {
    build(secret.to_vec(), account.into())?
        .get_qr_base64()
        .map_err(|e| anyhow::anyhow!("qr: {e}"))
}

pub fn verify(secret: &[u8], code: &str) -> bool {
    let Ok(totp) = build(secret.to_vec(), String::new()) else {
        return false;
    };
    totp.check_current(code).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_secret_is_20_bytes_and_random() {
        let a = generate_secret().unwrap();
        let b = generate_secret().unwrap();
        assert_eq!(a.len(), 20);
        assert_eq!(b.len(), 20);
        assert_ne!(a, b, "secrets must be random");
    }

    #[test]
    fn current_code_verifies_against_same_secret() {
        let secret = generate_secret().unwrap();
        let totp = build(secret.clone(), "user@helm.local".into()).unwrap();
        let code = totp.generate_current().unwrap();
        assert!(verify(&secret, &code));
    }

    #[test]
    fn wrong_code_is_rejected() {
        let secret = generate_secret().unwrap();
        assert!(!verify(&secret, "000000"));
        assert!(!verify(&secret, "not-a-code"));
    }

    #[test]
    fn qr_base64_is_non_empty_png() {
        let secret = generate_secret().unwrap();
        let qr = qr_base64_png(&secret, "user@helm.local").unwrap();
        assert!(qr.len() > 100);
    }

    #[test]
    fn provisioning_url_carries_issuer_and_account() {
        let secret = generate_secret().unwrap();
        let url = provisioning_url(&secret, "user@helm.local").unwrap();
        assert!(url.starts_with("otpauth://totp/"));
        assert!(url.contains(ISSUER));
        assert!(url.contains("user%40helm.local"));
    }
}
