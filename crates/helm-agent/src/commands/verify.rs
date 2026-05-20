//! Verify command signatures using the server's Ed25519 public key.
//!
//! The canonical bytes that are signed MUST match the server side exactly
//! (see `helm_server::crypto::signing::canonical_command_bytes`).

use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub fn build_key(raw: &[u8]) -> anyhow::Result<VerifyingKey> {
    if raw.len() != 32 {
        anyhow::bail!("verifying key must be 32 bytes, got {}", raw.len());
    }
    let mut buf = [0u8; 32];
    buf.copy_from_slice(raw);
    Ok(VerifyingKey::from_bytes(&buf)?)
}

pub fn canonical_bytes(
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

pub fn verify(key: &VerifyingKey, payload: &[u8], signature: &[u8]) -> bool {
    let Ok(sig) = Signature::from_slice(signature) else {
        return false;
    };
    key.verify(payload, &sig).is_ok()
}
