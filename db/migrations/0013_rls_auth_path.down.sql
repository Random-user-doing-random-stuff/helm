ALTER TABLE helm.enrollment_tokens ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.api_tokens        ENABLE ROW LEVEL SECURITY;
ALTER TABLE helm.users             ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_iso_enrollment_tokens ON helm.enrollment_tokens
    USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_api_tokens ON helm.api_tokens
    USING (tenant_id = helm.current_tenant_id());
CREATE POLICY tenant_iso_users ON helm.users
    USING (tenant_id = helm.current_tenant_id());
