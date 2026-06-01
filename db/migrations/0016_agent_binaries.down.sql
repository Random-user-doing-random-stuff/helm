DROP TABLE IF EXISTS helm.agent_binaries;

-- The 'agent_updated' enum value is left in place: PostgreSQL cannot drop an
-- enum value without recreating the type, and forward-only discipline (CLAUDE.md)
-- means we don't try. Harmless if unused.
