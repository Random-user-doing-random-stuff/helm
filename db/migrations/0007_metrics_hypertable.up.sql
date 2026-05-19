-- Time-series metrics: hypertable, compression, retention.

CREATE TABLE helm_metrics.metrics (
    device_id           UUID NOT NULL,
    tenant_id           UUID NOT NULL,
    ts                  TIMESTAMPTZ NOT NULL,
    -- CPU
    cpu_pct             REAL,
    cpu_load_1m         REAL,
    cpu_load_5m         REAL,
    cpu_load_15m        REAL,
    -- Memory
    mem_used_bytes      BIGINT,
    mem_total_bytes     BIGINT,
    mem_pct             REAL,
    swap_used_bytes     BIGINT,
    -- Disk
    disk_used_bytes     BIGINT,
    disk_total_bytes    BIGINT,
    disk_pct            REAL,
    disk_io_read_bps    BIGINT,
    disk_io_write_bps   BIGINT,
    -- Thermal
    temp_cpu_c          REAL,
    temp_max_c          REAL,
    throttle_count      INTEGER,
    -- Network
    net_rx_bps          BIGINT,
    net_tx_bps          BIGINT,
    net_rx_packets      BIGINT,
    net_tx_packets      BIGINT,
    net_errors          INTEGER,
    -- System
    uptime_seconds      BIGINT,
    process_count       INTEGER,
    -- Ingestion meta
    seq                 BIGINT NOT NULL,
    ingested_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (device_id, ts, seq)
);

SELECT create_hypertable('helm_metrics.metrics', 'ts',
    chunk_time_interval => INTERVAL '6 hours',
    if_not_exists => TRUE);

CREATE INDEX idx_metrics_tenant_ts ON helm_metrics.metrics (tenant_id, ts DESC);
CREATE INDEX idx_metrics_device_ts ON helm_metrics.metrics (device_id, ts DESC);

ALTER TABLE helm_metrics.metrics SET (
    timescaledb.compress,
    timescaledb.compress_segmentby = 'device_id, tenant_id',
    timescaledb.compress_orderby = 'ts DESC, seq DESC'
);

SELECT add_compression_policy('helm_metrics.metrics', INTERVAL '24 hours');
SELECT add_retention_policy('helm_metrics.metrics', INTERVAL '30 days');
