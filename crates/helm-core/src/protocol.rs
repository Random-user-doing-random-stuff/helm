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

#[cfg(test)]
mod tests {
    use super::*;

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
}
