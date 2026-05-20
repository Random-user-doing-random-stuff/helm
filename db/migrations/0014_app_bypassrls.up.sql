-- helm_app currently bypasses RLS.
--
-- The RLS policies in migration 0011 are defense-in-depth that activate when
-- the application sets `SET LOCAL helm.current_tenant_id = '<uuid>'` per
-- request. Wiring that uniformly across every sqlx call site (auth flow,
-- ingestion stream handler, alert engine, etc.) is a separate piece of work.
--
-- Until that lands, having RLS active without the session variable means
-- every INSERT/UPDATE/SELECT fails because `current_tenant_id()` returns
-- NULL and the policy excludes the row. That stops the dev workflow cold.
--
-- BYPASSRLS lets the application role write while keeping the policy
-- definitions in place (so the dump still documents the tenant boundary).
-- When the session-variable plumbing lands, we revert this in a follow-up
-- migration and rely on RLS again.

ALTER ROLE helm_app BYPASSRLS;
