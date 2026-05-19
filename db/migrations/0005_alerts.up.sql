-- Alert rules and firing alerts.

CREATE TABLE helm.alert_rules (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    description     TEXT,
    enabled         BOOLEAN NOT NULL DEFAULT true,
    selector        JSONB NOT NULL DEFAULT '{}'::jsonb,
    metric          TEXT NOT NULL,
    operator        TEXT NOT NULL,
    threshold       DOUBLE PRECISION NOT NULL,
    window_seconds  INTEGER NOT NULL DEFAULT 60,
    severity        helm.alert_severity NOT NULL,
    notify_email    TEXT[],
    notify_webhook  TEXT,
    created_by      UUID NOT NULL REFERENCES helm.users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_alert_rules_tenant_active ON helm.alert_rules (tenant_id) WHERE enabled;

CREATE TRIGGER trg_rules_updated BEFORE UPDATE ON helm.alert_rules
    FOR EACH ROW EXECUTE FUNCTION helm.touch_updated_at();

CREATE TABLE helm.alerts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE CASCADE,
    rule_id         UUID REFERENCES helm.alert_rules(id) ON DELETE SET NULL,
    device_id       UUID NOT NULL REFERENCES helm.devices(id) ON DELETE CASCADE,
    severity        helm.alert_severity NOT NULL,
    state           helm.alert_state NOT NULL DEFAULT 'firing',
    title           TEXT NOT NULL,
    description     TEXT,
    trigger_value   DOUBLE PRECISION,
    trigger_context JSONB NOT NULL DEFAULT '{}'::jsonb,
    fired_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    acknowledged_at TIMESTAMPTZ,
    acknowledged_by UUID REFERENCES helm.users(id),
    resolved_at     TIMESTAMPTZ,
    dedup_key       TEXT NOT NULL,
    UNIQUE (tenant_id, dedup_key, fired_at)
);

CREATE INDEX idx_alerts_tenant_firing ON helm.alerts (tenant_id, fired_at DESC)
    WHERE state = 'firing';
CREATE INDEX idx_alerts_device ON helm.alerts (device_id, fired_at DESC);
CREATE INDEX idx_alerts_dedup ON helm.alerts (tenant_id, dedup_key)
    WHERE state IN ('firing', 'acknowledged');
