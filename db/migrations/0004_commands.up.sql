-- Commands and registered scripts.

CREATE TABLE helm.commands (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE RESTRICT,
    device_id           UUID NOT NULL REFERENCES helm.devices(id) ON DELETE RESTRICT,
    issued_by           UUID NOT NULL REFERENCES helm.users(id),
    batch_id            UUID,
    kind                helm.command_kind NOT NULL,
    payload             JSONB NOT NULL DEFAULT '{}'::jsonb,
    signature           BYTEA NOT NULL,
    signed_at           TIMESTAMPTZ NOT NULL,
    status              helm.command_status NOT NULL DEFAULT 'pending',
    dispatched_at       TIMESTAMPTZ,
    acked_at            TIMESTAMPTZ,
    started_at          TIMESTAMPTZ,
    completed_at        TIMESTAMPTZ,
    timeout_at          TIMESTAMPTZ NOT NULL,
    exit_code           INTEGER,
    stdout              TEXT,
    stderr              TEXT,
    error_message       TEXT,
    idempotency_key     TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, idempotency_key)
);

CREATE INDEX idx_commands_device_recent ON helm.commands (device_id, created_at DESC);
CREATE INDEX idx_commands_pending       ON helm.commands (device_id, created_at)
    WHERE status IN ('pending', 'dispatched');
CREATE INDEX idx_commands_batch         ON helm.commands (batch_id) WHERE batch_id IS NOT NULL;
CREATE INDEX idx_commands_tenant_recent ON helm.commands (tenant_id, created_at DESC);

CREATE TABLE helm.scripts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    description     TEXT,
    content_hash    BYTEA NOT NULL,
    content         TEXT NOT NULL,
    interpreter     TEXT NOT NULL DEFAULT '/bin/sh',
    timeout_seconds INTEGER NOT NULL DEFAULT 60,
    created_by      UUID NOT NULL REFERENCES helm.users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    archived_at     TIMESTAMPTZ,
    UNIQUE (tenant_id, content_hash)
);

CREATE INDEX idx_scripts_tenant ON helm.scripts (tenant_id) WHERE archived_at IS NULL;
