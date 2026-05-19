-- Continuous aggregates: 1m / 5m / 1h rollups.

CREATE MATERIALIZED VIEW helm_metrics.metrics_1m
WITH (timescaledb.continuous) AS
SELECT
    device_id,
    tenant_id,
    time_bucket('1 minute', ts) AS bucket,
    avg(cpu_pct)         AS cpu_avg,
    max(cpu_pct)         AS cpu_max,
    avg(mem_pct)         AS mem_avg,
    max(mem_pct)         AS mem_max,
    avg(disk_pct)        AS disk_avg,
    max(temp_max_c)      AS temp_max,
    avg(net_rx_bps)      AS net_rx_avg,
    avg(net_tx_bps)      AS net_tx_avg,
    count(*)             AS sample_count
FROM helm_metrics.metrics
GROUP BY device_id, tenant_id, bucket
WITH NO DATA;

SELECT add_continuous_aggregate_policy('helm_metrics.metrics_1m',
    start_offset => INTERVAL '2 hours',
    end_offset   => INTERVAL '1 minute',
    schedule_interval => INTERVAL '1 minute');

CREATE MATERIALIZED VIEW helm_metrics.metrics_5m
WITH (timescaledb.continuous) AS
SELECT
    device_id,
    tenant_id,
    time_bucket('5 minutes', ts) AS bucket,
    avg(cpu_pct) AS cpu_avg, max(cpu_pct) AS cpu_max,
    avg(mem_pct) AS mem_avg, max(mem_pct) AS mem_max,
    avg(disk_pct) AS disk_avg, max(temp_max_c) AS temp_max,
    avg(net_rx_bps) AS net_rx_avg, avg(net_tx_bps) AS net_tx_avg
FROM helm_metrics.metrics
GROUP BY device_id, tenant_id, bucket
WITH NO DATA;

SELECT add_continuous_aggregate_policy('helm_metrics.metrics_5m',
    start_offset => INTERVAL '6 hours',
    end_offset   => INTERVAL '5 minutes',
    schedule_interval => INTERVAL '5 minutes');

CREATE MATERIALIZED VIEW helm_metrics.metrics_1h
WITH (timescaledb.continuous) AS
SELECT
    device_id, tenant_id,
    time_bucket('1 hour', ts) AS bucket,
    avg(cpu_pct) AS cpu_avg, max(cpu_pct) AS cpu_max,
    avg(mem_pct) AS mem_avg, max(mem_pct) AS mem_max,
    avg(disk_pct) AS disk_avg, max(temp_max_c) AS temp_max
FROM helm_metrics.metrics
GROUP BY device_id, tenant_id, bucket
WITH NO DATA;

SELECT add_continuous_aggregate_policy('helm_metrics.metrics_1h',
    start_offset => INTERVAL '2 days',
    end_offset   => INTERVAL '1 hour',
    schedule_interval => INTERVAL '15 minutes');

SELECT add_retention_policy('helm_metrics.metrics_1h', INTERVAL '1 year');
