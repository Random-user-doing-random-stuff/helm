-- Audit log with append-only hash chain.

CREATE TABLE helm.audit_log (
    id              BIGSERIAL PRIMARY KEY,
    tenant_id       UUID NOT NULL,
    actor_user_id   UUID,
    actor_token_id  UUID,
    actor_ip        INET,
    actor_ua        TEXT,
    action          helm.audit_action NOT NULL,
    target_type     TEXT,
    target_id       UUID,
    payload         JSONB NOT NULL DEFAULT '{}'::jsonb,
    prev_hash       BYTEA NOT NULL,
    entry_hash      BYTEA NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_audit_tenant_recent ON helm.audit_log (tenant_id, created_at DESC);
CREATE INDEX idx_audit_actor ON helm.audit_log (actor_user_id, created_at DESC)
    WHERE actor_user_id IS NOT NULL;
CREATE INDEX idx_audit_target ON helm.audit_log (target_type, target_id, created_at DESC)
    WHERE target_id IS NOT NULL;

-- Compute hash chain on insert.
CREATE OR REPLACE FUNCTION helm.audit_compute_hash()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
DECLARE
    canonical TEXT;
    last_hash BYTEA;
BEGIN
    SELECT entry_hash INTO last_hash
        FROM helm.audit_log
        WHERE tenant_id = NEW.tenant_id
        ORDER BY id DESC LIMIT 1;

    NEW.prev_hash := COALESCE(last_hash, decode('00', 'hex'));

    canonical := concat_ws('|',
        NEW.tenant_id::text,
        COALESCE(NEW.actor_user_id::text, ''),
        NEW.action::text,
        COALESCE(NEW.target_type, ''),
        COALESCE(NEW.target_id::text, ''),
        NEW.payload::text,
        NEW.created_at::text,
        encode(NEW.prev_hash, 'hex'));

    NEW.entry_hash := digest(canonical, 'sha256');
    RETURN NEW;
END;
$$;

CREATE TRIGGER trg_audit_hash BEFORE INSERT ON helm.audit_log
    FOR EACH ROW EXECUTE FUNCTION helm.audit_compute_hash();

-- Reject mutations beyond inserts.
CREATE OR REPLACE FUNCTION helm.prevent_audit_mutation()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'audit_log is append-only';
END;
$$;

CREATE TRIGGER audit_log_no_update BEFORE UPDATE ON helm.audit_log
    FOR EACH ROW EXECUTE FUNCTION helm.prevent_audit_mutation();
CREATE TRIGGER audit_log_no_delete BEFORE DELETE ON helm.audit_log
    FOR EACH ROW EXECUTE FUNCTION helm.prevent_audit_mutation();
