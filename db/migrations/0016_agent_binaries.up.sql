-- Over-the-air agent updates (ADR-0005).
--
-- Metadata for uploaded agent binaries. The bytes live on disk under the
-- server's `agent_binaries_dir` (content-addressed by sha256); this table is
-- the metadata source of truth. `signature` is Ed25519 over
-- canonical_manifest_bytes(version, arch, sha256, size_bytes), signed by
-- `helmctl agent-release push` with the command-signing key — the same trust
-- root agents already use to verify commands.

CREATE TABLE helm.agent_binaries (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    version      TEXT NOT NULL,
    arch         TEXT NOT NULL,        -- Rust target triple, e.g. aarch64-unknown-linux-gnu
    sha256       TEXT NOT NULL,        -- 64 lowercase hex chars
    size_bytes   BIGINT NOT NULL CHECK (size_bytes > 0),
    signature    BYTEA NOT NULL,       -- Ed25519 over the canonical manifest
    uploaded_by  UUID REFERENCES helm.users(id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (version, arch)
);

CREATE INDEX idx_agent_binaries_arch ON helm.agent_binaries (arch, created_at DESC);

-- A device confirming it came back up on a new version is agent-driven (NULL
-- actor), like `cert_rotated`. ADD VALUE is transaction-safe on PG12+ as long
-- as the new value isn't used in the same transaction (it isn't here).
ALTER TYPE helm.audit_action ADD VALUE IF NOT EXISTS 'agent_updated' AFTER 'cert_rotated';
