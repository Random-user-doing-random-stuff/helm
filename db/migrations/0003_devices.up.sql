-- Devices, enrollment tokens, certificate history.

CREATE TABLE helm.devices (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE RESTRICT,
    hostname            TEXT NOT NULL,
    description         TEXT,
    arch                TEXT,
    os_name             TEXT,
    os_version          TEXT,
    kernel_version      TEXT,
    model               TEXT,
    serial_number       TEXT,
    mac_address         MACADDR,
    public_ip           INET,
    private_ip          INET,
    agent_version       TEXT,
    agent_started_at    TIMESTAMPTZ,
    cert_fingerprint    TEXT UNIQUE,
    cert_issued_at      TIMESTAMPTZ,
    cert_expires_at     TIMESTAMPTZ,
    status              helm.device_status NOT NULL DEFAULT 'pending',
    last_seen_at        TIMESTAMPTZ,
    last_status_change  TIMESTAMPTZ NOT NULL DEFAULT now(),
    tags                JSONB NOT NULL DEFAULT '{}'::jsonb,
    location_label      TEXT,
    location_lat        DOUBLE PRECISION,
    location_lng        DOUBLE PRECISION,
    enrolled_at         TIMESTAMPTZ,
    enrolled_by         UUID REFERENCES helm.users(id),
    decommissioned_at   TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, hostname)
);

CREATE INDEX idx_devices_tenant         ON helm.devices (tenant_id) WHERE decommissioned_at IS NULL;
CREATE INDEX idx_devices_status         ON helm.devices (tenant_id, status) WHERE decommissioned_at IS NULL;
CREATE INDEX idx_devices_last_seen      ON helm.devices (last_seen_at);
CREATE INDEX idx_devices_tags           ON helm.devices USING GIN (tags);
CREATE INDEX idx_devices_cert_expiry    ON helm.devices (cert_expires_at) WHERE decommissioned_at IS NULL;

CREATE TRIGGER trg_devices_updated BEFORE UPDATE ON helm.devices
    FOR EACH ROW EXECUTE FUNCTION helm.touch_updated_at();

-- Track status changes on devices
CREATE OR REPLACE FUNCTION helm.track_device_status_change()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.status IS DISTINCT FROM OLD.status THEN
        NEW.last_status_change = now();
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER trg_devices_status BEFORE UPDATE OF status ON helm.devices
    FOR EACH ROW EXECUTE FUNCTION helm.track_device_status_change();

CREATE TABLE helm.enrollment_tokens (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE CASCADE,
    created_by      UUID NOT NULL REFERENCES helm.users(id),
    token_hash      BYTEA NOT NULL UNIQUE,
    hostname_hint   TEXT,
    tags            JSONB NOT NULL DEFAULT '{}'::jsonb,
    expires_at      TIMESTAMPTZ NOT NULL,
    used_at         TIMESTAMPTZ,
    used_by_device  UUID REFERENCES helm.devices(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_enrollment_pending ON helm.enrollment_tokens (tenant_id, expires_at)
    WHERE used_at IS NULL;

CREATE TABLE helm.device_certificates (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    device_id       UUID NOT NULL REFERENCES helm.devices(id) ON DELETE CASCADE,
    fingerprint     TEXT NOT NULL UNIQUE,
    serial_number   NUMERIC NOT NULL,
    issued_at       TIMESTAMPTZ NOT NULL,
    expires_at      TIMESTAMPTZ NOT NULL,
    revoked_at      TIMESTAMPTZ,
    revoke_reason   TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_dev_certs_device   ON helm.device_certificates (device_id);
CREATE INDEX idx_dev_certs_active   ON helm.device_certificates (device_id) WHERE revoked_at IS NULL;
