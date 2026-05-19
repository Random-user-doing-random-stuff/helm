-- Row-level security: defense-in-depth tenant isolation.
-- Application sets `SET LOCAL helm.current_tenant_id = '<uuid>';` per request.

CREATE OR REPLACE FUNCTION helm.current_tenant_id() RETURNS UUID
LANGUAGE plpgsql STABLE AS $$
BEGIN
    RETURN current_setting('helm.current_tenant_id', true)::uuid;
EXCEPTION WHEN OTHERS THEN
    RETURN NULL;
END;
$$;

ALTER TABLE helm.devices            ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.users              ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.commands           ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.alerts             ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.alert_rules        ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.audit_log          ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.scripts            ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.api_tokens         ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.enrollment_tokens  ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.device_certificates ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_iso_devices            ON helm.devices             USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_users              ON helm.users               USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_commands           ON helm.commands            USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_alerts             ON helm.alerts              USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_alert_rules        ON helm.alert_rules         USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_audit              ON helm.audit_log           USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_scripts            ON helm.scripts             USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_api_tokens         ON helm.api_tokens          USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_enrollment_tokens  ON helm.enrollment_tokens   USING (tenant_id = helm.current_tenant_id());

-- Device certificates: filter via parent device row.
CREATE POLICY tenant_iso_dev_certs ON helm.device_certificates
    USING (EXISTS (
        SELECT 1 FROM helm.devices d
         WHERE d.id = device_id AND d.tenant_id = helm.current_tenant_id()
    ));
