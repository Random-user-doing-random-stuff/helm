-- Init: schemas, extensions, shared enums.

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "citext";
CREATE EXTENSION IF NOT EXISTS "timescaledb";
CREATE EXTENSION IF NOT EXISTS "pg_stat_statements";
CREATE EXTENSION IF NOT EXISTS "btree_gin";

CREATE SCHEMA IF NOT EXISTS helm;
CREATE SCHEMA IF NOT EXISTS helm_metrics;
CREATE SCHEMA IF NOT EXISTS helm_internal;

-- Device lifecycle
CREATE TYPE helm.device_status AS ENUM (
    'pending',
    'online',
    'degraded',
    'critical',
    'offline',
    'decommissioned'
);

-- Command states
CREATE TYPE helm.command_status AS ENUM (
    'pending',
    'dispatched',
    'acked',
    'running',
    'succeeded',
    'failed',
    'timeout',
    'cancelled'
);

CREATE TYPE helm.command_kind AS ENUM (
    'reboot',
    'shutdown',
    'restart_service',
    'clear_tmp',
    'update_agent',
    'rotate_cert',
    'run_script',
    'collect_diagnostics'
);

CREATE TYPE helm.user_role AS ENUM ('viewer', 'operator', 'admin', 'owner');

CREATE TYPE helm.alert_severity AS ENUM ('info', 'warn', 'error', 'critical');
CREATE TYPE helm.alert_state AS ENUM ('firing', 'acknowledged', 'resolved', 'suppressed');

CREATE TYPE helm.audit_action AS ENUM (
    'login', 'logout', 'login_failed',
    'user_created', 'user_updated', 'user_deleted',
    'device_enrolled', 'device_updated', 'device_decommissioned',
    'command_issued', 'command_cancelled',
    'cert_issued', 'cert_revoked',
    'alert_rule_created', 'alert_rule_updated', 'alert_rule_deleted',
    'settings_changed'
);

-- updated_at trigger function (shared)
CREATE OR REPLACE FUNCTION helm.touch_updated_at()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$;
