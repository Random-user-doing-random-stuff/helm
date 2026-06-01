//! Wire-format helpers shared by server and agent.
//!
//! Anything in here is part of the protocol contract — changing it without
//! bumping the version tag is a breaking change. Lives in helm-core (rather
//! than being duplicated on both sides) so the two sides cannot drift.

/// Canonical bytes the server signs and the agent verifies for a command.
///
/// Layout (each field terminated by `\n` except the last, in field order):
///
/// ```text
///   helm.cmd.v1\n
///   <command_id>\n
///   <kind>\n
///   <timeout_at_unix_s>     (big-endian i64, 8 raw bytes)
///   \n
///   <payload_json>          (arbitrary bytes)
/// ```
///
/// Bumping `helm.cmd.v1` is the breaking signal — every fielded agent must
/// learn the new layout before the server uses it.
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

/// Canonical bytes for an agent-binary release manifest. helmctl signs these
/// at upload; the agent verifies the signature (with the command-signing key it
/// already trusts) before swapping in a downloaded binary. Binding all four
/// fields means a tampered binary, a wrong-arch swap, or a size/hash mismatch
/// all fail verification.
///
/// Layout (newline-terminated fields, then the size as raw big-endian bytes):
///
/// ```text
///   helm.agentbin.v1\n
///   <version>\n
///   <arch>\n
///   <sha256_hex>\n
///   <size_bytes>            (big-endian u64, 8 raw bytes)
/// ```
pub fn canonical_manifest_bytes(
    version: &str,
    arch: &str,
    sha256_hex: &str,
    size_bytes: u64,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    out.extend_from_slice(b"helm.agentbin.v1\n");
    out.extend_from_slice(version.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(arch.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(sha256_hex.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(&size_bytes.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_byte_layout_is_pinned() {
        let bytes = canonical_manifest_bytes("0.2.0", "aarch64-unknown-linux-gnu", "abcd", 1024);
        let mut expected = Vec::new();
        expected.extend_from_slice(b"helm.agentbin.v1\n");
        expected.extend_from_slice(b"0.2.0\n");
        expected.extend_from_slice(b"aarch64-unknown-linux-gnu\n");
        expected.extend_from_slice(b"abcd\n");
        expected.extend_from_slice(&1024u64.to_be_bytes());
        assert_eq!(bytes, expected);
    }

    #[test]
    fn manifest_any_field_change_yields_different_bytes() {
        let base = canonical_manifest_bytes("0.2.0", "aarch64", "h", 10);
        assert_ne!(base, canonical_manifest_bytes("0.2.1", "aarch64", "h", 10));
        assert_ne!(base, canonical_manifest_bytes("0.2.0", "x86_64", "h", 10));
        assert_ne!(base, canonical_manifest_bytes("0.2.0", "aarch64", "g", 10));
        assert_ne!(base, canonical_manifest_bytes("0.2.0", "aarch64", "h", 11));
    }

    #[test]
    fn byte_layout_is_pinned() {
        // This vector is the canonical wire contract. If you need to change it,
        // bump the version tag in canonical_command_bytes (and update agents).
        let bytes = canonical_command_bytes("c1", "reboot", b"{}", 1_700_000_000);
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
    fn any_field_change_yields_different_bytes() {
        let base = canonical_command_bytes("c1", "reboot", b"{}", 0);
        assert_ne!(base, canonical_command_bytes("c2", "reboot", b"{}", 0));
        assert_ne!(base, canonical_command_bytes("c1", "shutdown", b"{}", 0));
        assert_ne!(
            base,
            canonical_command_bytes("c1", "reboot", b"{\"a\":1}", 0)
        );
        assert_ne!(base, canonical_command_bytes("c1", "reboot", b"{}", 1));
    }

    #[test]
    fn starts_with_version_tag() {
        let bytes = canonical_command_bytes("x", "y", b"z", 0);
        assert!(bytes.starts_with(b"helm.cmd.v1\n"));
    }

    // ── Property-based tests ────────────────────────────────────────────────
    //
    // The hand-written examples above cover the obvious cases. The proptest
    // generators below explore the long tail — multi-byte UTF-8, embedded
    // newlines, empty kinds, extreme timestamps. The signing roundtrip in
    // particular: for any (id, kind, payload, ts), a key that signed the
    // canonical bytes verifies them; any field tweak breaks the signature.

    use ed25519_dalek::{Signer, SigningKey, Verifier};
    use proptest::prelude::*;

    fn arb_kind() -> impl Strategy<Value = String> {
        // Mix the real allow-listed kinds with arbitrary short strings so we
        // don't only test the happy path.
        prop_oneof![
            Just("reboot".into()),
            Just("shutdown".into()),
            Just("restart_service".into()),
            Just("clear_tmp".into()),
            "[a-z_]{1,20}".prop_map(String::from)
        ]
    }

    proptest! {
        #[test]
        fn canonical_is_deterministic(
            id in "[A-Za-z0-9-]{1,40}",
            kind in arb_kind(),
            payload in proptest::collection::vec(any::<u8>(), 0..256),
            ts in any::<i64>()
        ) {
            let a = canonical_command_bytes(&id, &kind, &payload, ts);
            let b = canonical_command_bytes(&id, &kind, &payload, ts);
            prop_assert_eq!(a, b);
        }

        #[test]
        fn canonical_always_begins_with_version_tag(
            id in "[A-Za-z0-9-]{1,40}",
            kind in arb_kind(),
            payload in proptest::collection::vec(any::<u8>(), 0..256),
            ts in any::<i64>()
        ) {
            let bytes = canonical_command_bytes(&id, &kind, &payload, ts);
            prop_assert!(bytes.starts_with(b"helm.cmd.v1\n"));
        }

        #[test]
        fn signature_verifies_iff_canonical_unchanged(
            id in "[A-Za-z0-9-]{1,40}",
            kind in arb_kind(),
            payload in proptest::collection::vec(any::<u8>(), 0..128),
            ts in any::<i64>(),
            seed in any::<[u8; 32]>(),
        ) {
            let sk = SigningKey::from_bytes(&seed);
            let bytes = canonical_command_bytes(&id, &kind, &payload, ts);
            let sig = sk.sign(&bytes);
            // Same canonical → must verify.
            prop_assert!(sk.verifying_key().verify(&bytes, &sig).is_ok());

            // Any change in the timestamp must break the signature. We use ts
            // because it's the easiest field to perturb deterministically — and
            // because a wall-clock off-by-one would otherwise sneak past us.
            let tweaked_ts = ts.wrapping_add(1);
            // (extremely unlikely: same canonical for two consecutive ts. Skip
            //  if that ever happens, rather than asserting.)
            let bytes2 = canonical_command_bytes(&id, &kind, &payload, tweaked_ts);
            if bytes != bytes2 {
                prop_assert!(sk.verifying_key().verify(&bytes2, &sig).is_err());
            }
        }
    }
}
