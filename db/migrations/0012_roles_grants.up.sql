-- Application roles. Run as superuser. Passwords seeded via env-driven script in prod.

DO $$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'helm_app') THEN
        CREATE ROLE helm_app LOGIN PASSWORD 'devpass';
    END IF;
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'helm_readonly') THEN
        CREATE ROLE helm_readonly LOGIN PASSWORD 'devpass';
    END IF;
END $$;

GRANT USAGE ON SCHEMA helm, helm_metrics, helm_internal TO helm_app;

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA helm TO helm_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA helm_internal TO helm_app;
GRANT SELECT, INSERT ON ALL TABLES IN SCHEMA helm_metrics TO helm_app;

-- audit_log: insert only (no update/delete) beyond what triggers enforce.
REVOKE UPDATE, DELETE ON helm.audit_log FROM helm_app;
GRANT INSERT ON helm.audit_log TO helm_app;

GRANT USAGE ON ALL SEQUENCES IN SCHEMA helm TO helm_app;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA helm_internal TO helm_app;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA helm_metrics TO helm_app;

-- Readonly role for BI / analytics.
GRANT USAGE ON SCHEMA helm, helm_metrics TO helm_readonly;
GRANT SELECT ON ALL TABLES IN SCHEMA helm TO helm_readonly;
GRANT SELECT ON ALL TABLES IN SCHEMA helm_metrics TO helm_readonly;

-- Future tables inherit grants.
ALTER DEFAULT PRIVILEGES IN SCHEMA helm GRANT SELECT, INSERT, UPDATE ON TABLES TO helm_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA helm_internal GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO helm_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA helm_metrics GRANT SELECT, INSERT ON TABLES TO helm_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA helm GRANT SELECT ON TABLES TO helm_readonly;
ALTER DEFAULT PRIVILEGES IN SCHEMA helm_metrics GRANT SELECT ON TABLES TO helm_readonly;
