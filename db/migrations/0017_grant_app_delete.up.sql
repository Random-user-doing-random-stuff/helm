-- Fix: helm_app was granted SELECT/INSERT/UPDATE on schema `helm` (migration
-- 0012) but never DELETE, so every hard delete through the app (alert rules,
-- users, scripts, …) failed with "permission denied for table …". The original
-- intent was full CRUD except the append-only audit_log; this restores DELETE.

GRANT DELETE ON ALL TABLES IN SCHEMA helm TO helm_app;

-- audit_log stays append-only — re-revoke the DELETE the blanket grant just
-- handed out (matches the REVOKE in 0012).
REVOKE DELETE ON helm.audit_log FROM helm_app;

-- Future tables in `helm` inherit DELETE too (0012's default privileges omitted it).
ALTER DEFAULT PRIVILEGES IN SCHEMA helm GRANT DELETE ON TABLES TO helm_app;
