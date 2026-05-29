-- No-op: PostgreSQL cannot DROP a value from an enum type without recreating
-- the type (and rewriting every column that uses it), which is unsafe against
-- existing audit rows that may already reference 'cert_rotated'. Leaving the
-- value in place is harmless — nothing requires it to be emitted. This matches
-- the forward-only migration discipline in CLAUDE.md.
SELECT 1;
