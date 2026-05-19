-- Dev seed: single tenant + admin user.
-- Password "devpass" hashed with argon2id (regenerate for real envs).

INSERT INTO helm.tenants (id, slug, name, plan, max_devices)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'dev',
    'Development Tenant',
    'unlimited',
    10000
) ON CONFLICT (slug) DO NOTHING;

-- Placeholder hash — replace with actual argon2id output before use:
--   echo -n "devpass" | argon2 saltsalt -id -t 2 -m 16 -p 1 -e
INSERT INTO helm.users (tenant_id, email, password_hash, full_name, role)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'admin@helm.local',
    '$argon2id$v=19$m=65536,t=2,p=1$REPLACE_ME$REPLACE_ME',
    'Dev Admin',
    'owner'
) ON CONFLICT (tenant_id, email) DO NOTHING;
