//! Verify command signatures using the server's Ed25519 public key.
//!
//! The canonical-bytes helper is re-exported from `helm-core` so the agent
//! and the server cannot drift — there is exactly one byte-layout impl.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub use helm_core::protocol::canonical_command_bytes as canonical_bytes;

pub fn build_key(raw: &[u8]) -> anyhow::Result<VerifyingKey> {
    if raw.len() != 32 {
        anyhow::bail!("verifying key must be 32 bytes, got {}", raw.len());
    }
    let mut buf = [0u8; 32];
    buf.copy_from_slice(raw);
    Ok(VerifyingKey::from_bytes(&buf)?)
}

pub fn verify(key: &VerifyingKey, payload: &[u8], signature: &[u8]) -> bool {
    let Ok(sig) = Signature::from_slice(signature) else {
        return false;
    };
    key.verify(payload, &sig).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn signer() -> SigningKey {
        SigningKey::from_bytes(&[3u8; 32])
    }

    #[test]
    fn build_key_rejects_wrong_length() {
        assert!(build_key(&[0; 16]).is_err());
        assert!(build_key(&[0; 33]).is_err());
        assert!(build_key(&[0; 32]).is_ok());
    }

    #[test]
    fn canonical_bytes_match_server_layout() {
        // Stable test vector — a change here is breaking and must also change
        // the matching server-side helper.
        let bytes = canonical_bytes("c1", "reboot", b"{}", 1_700_000_000);
        let mut expected = Vec::new();
        expected.extend_from_slice(b"helm.cmd.v1\n");
        expected.extend_from_slice(b"c1\n");
        expected.extend_from_slice(b"reboot\n");
        expected.extend_from_slice(&1_700_000_000i64.to_be_bytes());
        expected.push(b'\n');
        expected.extend_from_slice(b"{}");
        assert_eq!(bytes, expected);
    }

    #[test]
    fn verify_accepts_valid_signature_over_canonical() {
        let sk = signer();
        let bytes = canonical_bytes("c1", "clear_tmp", b"{}", 1_700_000_000);
        let sig = sk.sign(&bytes).to_bytes();
        assert!(verify(&sk.verifying_key(), &bytes, &sig));
    }

    #[test]
    fn verify_rejects_bad_signature_length() {
        let sk = signer();
        let bytes = canonical_bytes("c1", "reboot", b"{}", 1_700_000_000);
        // Empty / wrong-length signatures must not panic.
        assert!(!verify(&sk.verifying_key(), &bytes, &[]));
        assert!(!verify(&sk.verifying_key(), &bytes, &[0; 10]));
    }

    #[test]
    fn verify_rejects_signature_over_different_bytes() {
        let sk = signer();
        let a = canonical_bytes("c1", "reboot", b"{}", 1_700_000_000);
        let b = canonical_bytes("c1", "shutdown", b"{}", 1_700_000_000);
        let sig_a = sk.sign(&a).to_bytes();
        assert!(!verify(&sk.verifying_key(), &b, &sig_a));
    }
}
