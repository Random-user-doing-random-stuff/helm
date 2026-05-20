-- RLS doesn't fit the auth path.
--
-- Tables looked up *before* we know the tenant (login by email, agent
-- enrollment by token hash, API-token auth by hash) cannot rely on
-- `current_tenant_id()` because the session variable hasn't been set yet —
-- the *point* of the lookup is to discover the tenant.
--
-- Drop RLS on those tables. They are still tenant-scoped at the application
-- layer; every read that returns rows for a user/agent/api-key still filters
-- by `tenant_id`. RLS remains the second line of defense for the operational
-- tables (devices, commands, alerts, audit_log, scripts, device_certificates).

DROP POLICY IF EXISTS tenant_iso_users             ON helm.users;
DROP POLICY IF EXISTS tenant_iso_api_tokens        ON helm.api_tokens;
DROP POLICY IF EXISTS tenant_iso_enrollment_tokens ON helm.enrollment_tokens;

ALTER TABLE helm.users             DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.api_tokens        DISABLE ROW LEVEL SECURITY;
ALTER TABLE helm.enrollment_tokens DISABLE ROW LEVEL SECURITY;
