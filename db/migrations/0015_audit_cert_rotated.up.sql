-- Add a distinct audit action for certificate rotation.
--
-- Rotation is a security-relevant event distinct from initial issuance
-- (`cert_issued` is emitted at enrollment): operators want to grep the audit
-- log for rotation activity on its own. The agent calls RotateCert
-- autonomously, so these rows have a NULL actor_user_id (no human in the loop).
--
-- ADD VALUE runs fine inside the migration transaction on PostgreSQL 12+
-- because the new value is not *used* until a later, separate transaction.
ALTER TYPE helm.audit_action ADD VALUE IF NOT EXISTS 'cert_rotated' AFTER 'cert_revoked';
