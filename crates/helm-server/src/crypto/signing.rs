//! Ed25519 command signing.
//!
//! Every command dispatched to a device carries a detached signature over its
//! canonical byte representation (`canonical_bytes`). The agent verifies with
//! the server's public key (delivered in `HelloAck`) before executing.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use std::path::Path;

pub struct CommandSigner {
    signing: SigningKey,
}

impl CommandSigner {
    /// Load a 32-byte key from disk (hex-encoded), or generate + persist a new one.
    pub fn load_or_generate(path: &Path) -> anyhow::Result<Self> {
        if path.exists() {
            let raw = std::fs::read_to_string(path)?;
            let bytes = hex::decode(raw.trim())?;
            if bytes.len() != 32 {
                anyhow::bail!("signing key must be 32 bytes, got {}", bytes.len());
            }
            let mut buf = [0u8; 32];
            buf.copy_from_slice(&bytes);
            return Ok(Self {
                signing: SigningKey::from_bytes(&buf),
            });
        }
        // Build an Ed25519 key directly from OS-derived entropy. Avoids
        // depending on rand's RngCore trait, which changes between versions.
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|e| anyhow::anyhow!("getrandom: {e}"))?;
        let signing = SigningKey::from_bytes(&seed);
        let bytes = signing.to_bytes();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, hex::encode(bytes))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        tracing::warn!(
            path = %path.display(),
            "generated new command-signing key — back this up"
        );
        Ok(Self { signing })
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing.verifying_key()
    }

    pub fn verifying_key_bytes(&self) -> [u8; 32] {
        self.signing.verifying_key().to_bytes()
    }

    pub fn verifying_key_hex(&self) -> String {
        hex::encode(self.verifying_key_bytes())
    }

    pub fn sign(&self, payload: &[u8]) -> Signature {
        self.signing.sign(payload)
    }
}

/// Counterpart of `CommandSigner::sign`. Exposed for tests and future server-side
/// verification (e.g. when persisting acks).
#[allow(dead_code)]
pub fn verify(key: &VerifyingKey, payload: &[u8], sig: &Signature) -> bool {
    key.verify(payload, sig).is_ok()
}

/// Re-export from `helm_core::protocol` so server and agent cannot drift —
/// there is exactly one byte-layout implementation.
pub use helm_core::protocol::canonical_command_bytes;

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    fn fixed_signer() -> CommandSigner {
        // Deterministic seed so test results are stable across machines.
        CommandSigner {
            signing: SigningKey::from_bytes(&[7u8; 32]),
        }
    }

    #[test]
    fn signature_roundtrips() {
        let s = fixed_signer();
        let bytes = b"hello";
        let sig = s.sign(bytes);
        assert!(verify(&s.verifying_key(), bytes, &sig));
    }

    #[test]
    fn signature_rejects_tampered_payload() {
        let s = fixed_signer();
        let sig = s.sign(b"hello");
        assert!(!verify(&s.verifying_key(), b"hellp", &sig));
    }

    #[test]
    fn signature_rejects_other_key() {
        let s = fixed_signer();
        let other = CommandSigner {
            signing: SigningKey::from_bytes(&[9u8; 32]),
        };
        let sig = s.sign(b"hello");
        assert!(!verify(&other.verifying_key(), b"hello", &sig));
    }

    #[test]
    fn canonical_bytes_are_deterministic() {
        let a = canonical_command_bytes("cmd1", "reboot", b"{}", 1_700_000_000);
        let b = canonical_command_bytes("cmd1", "reboot", b"{}", 1_700_000_000);
        assert_eq!(a, b);
    }

    #[test]
    fn canonical_bytes_change_if_any_field_changes() {
        let base = canonical_command_bytes("cmd1", "reboot", b"{}", 1_700_000_000);
        assert_ne!(
            base,
            canonical_command_bytes("cmd2", "reboot", b"{}", 1_700_000_000)
        );
        assert_ne!(
            base,
            canonical_command_bytes("cmd1", "shutdown", b"{}", 1_700_000_000)
        );
        assert_ne!(
            base,
            canonical_command_bytes("cmd1", "reboot", b"{\"x\":1}", 1_700_000_000)
        );
        assert_ne!(
            base,
            canonical_command_bytes("cmd1", "reboot", b"{}", 1_700_000_001)
        );
    }

    #[test]
    fn canonical_bytes_start_with_version_tag() {
        // The version tag is the only thing in the canonical form that signals
        // a breaking change. If we ever change it, every device must update.
        let bytes = canonical_command_bytes("c", "k", b"p", 0);
        assert!(bytes.starts_with(b"helm.cmd.v1\n"), "got {bytes:?}");
    }

    #[test]
    fn load_or_generate_persists_and_reloads() {
        let dir = std::env::temp_dir().join(format!("helm-signer-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("signer.key");

        let first = CommandSigner::load_or_generate(&path).unwrap();
        let key_first = first.verifying_key_bytes();
        let second = CommandSigner::load_or_generate(&path).unwrap();
        assert_eq!(
            key_first,
            second.verifying_key_bytes(),
            "key must survive reload"
        );

        std::fs::remove_dir_all(&dir).ok();
    }
}
