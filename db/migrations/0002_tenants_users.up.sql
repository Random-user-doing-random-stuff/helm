-- Tenants, users, sessions, API tokens.

CREATE TABLE helm.tenants (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug            CITEXT NOT NULL UNIQUE,
    name            TEXT NOT NULL,
    plan            TEXT NOT NULL DEFAULT 'free',
    max_devices     INTEGER NOT NULL DEFAULT 100,
    settings        JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at      TIMESTAMPTZ
);

CREATE INDEX idx_tenants_active ON helm.tenants (id) WHERE deleted_at IS NULL;

CREATE TRIGGER trg_tenants_updated BEFORE UPDATE ON helm.tenants
    FOR EACH ROW EXECUTE FUNCTION helm.touch_updated_at();

CREATE TABLE helm.users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE RESTRICT,
    email           CITEXT NOT NULL,
    password_hash   TEXT NOT NULL,
    full_name       TEXT,
    role            helm.user_role NOT NULL DEFAULT 'viewer',
    totp_secret     BYTEA,
    totp_enabled    BOOLEAN NOT NULL DEFAULT false,
    last_login_at   TIMESTAMPTZ,
    failed_logins   INTEGER NOT NULL DEFAULT 0,
    locked_until    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at      TIMESTAMPTZ,
    UNIQUE (tenant_id, email)
);

CREATE INDEX idx_users_tenant_active ON helm.users (tenant_id) WHERE deleted_at IS NULL;

CREATE TRIGGER trg_users_updated BEFORE UPDATE ON helm.users
    FOR EACH ROW EXECUTE FUNCTION helm.touch_updated_at();

CREATE TABLE helm.user_sessions (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID NOT NULL REFERENCES helm.users(id) ON DELETE CASCADE,
    refresh_token_hash  BYTEA NOT NULL UNIQUE,
    user_agent          TEXT,
    ip_address          INET,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at          TIMESTAMPTZ NOT NULL,
    revoked_at          TIMESTAMPTZ
);

CREATE INDEX idx_sessions_user ON helm.user_sessions (user_id) WHERE revoked_at IS NULL;
CREATE INDEX idx_sessions_expiry ON helm.user_sessions (expires_at) WHERE revoked_at IS NULL;

CREATE TABLE helm.api_tokens (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES helm.tenants(id) ON DELETE CASCADE,
    created_by      UUID NOT NULL REFERENCES helm.users(id),
    name            TEXT NOT NULL,
    token_hash      BYTEA NOT NULL UNIQUE,
    prefix          TEXT NOT NULL,
    scopes          TEXT[] NOT NULL,
    last_used_at    TIMESTAMPTZ,
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at      TIMESTAMPTZ
);

CREATE INDEX idx_api_tokens_tenant ON helm.api_tokens (tenant_id) WHERE revoked_at IS NULL;
