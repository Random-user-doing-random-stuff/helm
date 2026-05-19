-- Non-metric telemetry stream (throttle events, OOM kills, agent restarts).

CREATE TABLE helm_metrics.events (
    device_id       UUID NOT NULL,
    tenant_id       UUID NOT NULL,
    ts              TIMESTAMPTZ NOT NULL,
    kind            TEXT NOT NULL,
    severity        TEXT NOT NULL,
    message         TEXT,
    context         JSONB NOT NULL DEFAULT '{}'::jsonb,
    seq             BIGINT NOT NULL,
    ingested_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (device_id, ts, seq)
);

SELECT create_hypertable('helm_metrics.events', 'ts',
    chunk_time_interval => INTERVAL '1 day',
    if_not_exists => TRUE);

CREATE INDEX idx_events_tenant ON helm_metrics.events (tenant_id, ts DESC);
CREATE INDEX idx_events_kind   ON helm_metrics.events (kind, ts DESC);

ALTER TABLE helm_metrics.events SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'device_id'
);

SELECT add_compression_policy('helm_metrics.events', INTERVAL '7 days');
SELECT add_retention_policy('helm_metrics.events', INTERVAL '90 days');
