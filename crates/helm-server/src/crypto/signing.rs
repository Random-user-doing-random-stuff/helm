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

/// Canonical bytes signed over for a command. **Must** match exactly on
/// agent and server, including field ordering. Bumping the version constant
/// is a breaking change.
/// Routing to a specific device is enforced server-side via the outbox;
/// the signature here proves the *server* issued this command-id / kind /
/// payload tuple, which is sufficient given that the agent's outbox is
/// per-device.
pub fn canonical_command_bytes(
    command_id: &str,
    kind: &str,
    payload_json: &[u8],
    timeout_at_unix_s: i64,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(128 + payload_json.len());
    out.extend_from_slice(b"helm.cmd.v1\n");
    out.extend_from_slice(command_id.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(kind.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(&timeout_at_unix_s.to_be_bytes());
    out.push(b'\n');
    out.extend_from_slice(payload_json);
    out
}
