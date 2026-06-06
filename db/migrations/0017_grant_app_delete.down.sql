-- Revert: take DELETE back away from helm_app on schema `helm`.
ALTER DEFAULT PRIVILEGES IN SCHEMA helm REVOKE DELETE ON TABLES FROM helm_app;
REVOKE DELETE ON ALL TABLES IN SCHEMA helm FROM helm_app;
