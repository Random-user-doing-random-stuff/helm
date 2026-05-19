DROP POLICY IF EXISTS tenant_iso_dev_certs            ON helm.device_certificates;
DROP POLICY IF EXISTS tenant_iso_enrollment_tokens    ON helm.enrollment_tokens;
DROP POLICY IF EXISTS tenant_iso_api_tokens           ON helm.api_tokens;
DROP POLICY IF EXISTS tenant_iso_scripts              ON helm.scripts;
DROP POLICY IF EXISTS tenant_iso_audit                ON helm.audit_log;
DROP POLICY IF EXISTS tenant_iso_alert_rules          ON helm.alert_rules;
DROP POLICY IF EXISTS tenant_iso_alerts               ON helm.alerts;
DROP POLICY IF EXISTS tenant_iso_commands             ON helm.commands;
DROP POLICY IF EXISTS tenant_iso_users                ON helm.users;
DROP POLICY IF EXISTS tenant_iso_devices              ON helm.devices;

ALTER TABLE helm.device_certificates DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.enrollment_tokens   DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.api_tokens          DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.scripts             DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.audit_log           DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.alert_rules         DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.alerts              DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.commands            DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.users               DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.devices             DISABLE ROW LEVEL SECURITY;

DROP FUNCTION IF EXISTS helm.current_tenant_id();
