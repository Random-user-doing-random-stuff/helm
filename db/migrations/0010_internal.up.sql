-- Internal: command outbox, heartbeats, job locks.

CREATE TABLE helm_internal.command_outbox (
    command_id      UUID PRIMARY KEY REFERENCES helm.commands(id) ON DELETE CASCADE,
    device_id       UUID NOT NULL,
    enqueued_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    deliver_after   TIMESTAMPTZ NOT NULL DEFAULT now(),
    attempt_count   INTEGER NOT NULL DEFAULT 0,
    last_attempt_at TIMESTAMPTZ
);

CREATE INDEX idx_outbox_pending ON helm_internal.command_outbox (device_id, deliver_after);

CREATE TABLE helm_internal.device_heartbeats (
    device_id       UUID PRIMARY KEY REFERENCES helm.devices(id) ON DELETE CASCADE,
    last_ack_seq    BIGINT NOT NULL DEFAULT 0,
    last_seen_at    TIMESTAMPTZ NOT NULL,
    connection_id   UUID,
    server_node     TEXT
);

CREATE TABLE helm_internal.jobs (
    name            TEXT PRIMARY KEY,
    locked_by       TEXT,
    locked_at       TIMESTAMPTZ,
    last_run_at     TIMESTAMPTZ,
    last_run_status TEXT,
    last_run_error  TEXT
);
