use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid, // user_id
    pub tid: Uuid, // tenant_id
    pub role: String,
    pub exp: i64,
    pub iat: i64,
}

pub fn issue(
    secret: &str,
    user_id: Uuid,
    tenant_id: Uuid,
    role: &str,
    ttl_seconds: i64,
) -> anyhow::Result<String> {
    let now = chrono::Utc::now().timestamp();
    let claims = Claims {
        sub: user_id,
        tid: tenant_id,
        role: role.into(),
        iat: now,
        exp: now + ttl_seconds,
    };
    Ok(encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?)
}

pub fn verify(secret: &str, token: &str) -> anyhow::Result<Claims> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token() -> (Uuid, Uuid, String) {
        let user = Uuid::new_v4();
        let tenant = Uuid::new_v4();
        let t = issue("test-secret", user, tenant, "owner", 3600).unwrap();
        (user, tenant, t)
    }

    #[test]
    fn issue_roundtrips_through_verify() {
        let (user, tenant, t) = token();
        let claims = verify("test-secret", &t).unwrap();
        assert_eq!(claims.sub, user);
        assert_eq!(claims.tid, tenant);
        assert_eq!(claims.role, "owner");
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn wrong_secret_is_rejected() {
        let (_, _, t) = token();
        assert!(verify("other-secret", &t).is_err());
    }

    #[test]
    fn tampered_token_is_rejected() {
        let (_, _, t) = token();
        let parts: Vec<&str> = t.split('.').collect();
        assert_eq!(parts.len(), 3);
        // Flip the payload section; signature won't match anymore.
        let mid_flipped: String = parts[1].chars().rev().collect();
        let tampered = format!("{}.{}.{}", parts[0], mid_flipped, parts[2]);
        assert!(verify("test-secret", &tampered).is_err());
    }

    #[test]
    fn expired_token_is_rejected() {
        // jsonwebtoken's default Validation includes a 60s leeway for clock skew,
        // so the TTL has to be comfortably past that for the test to pass.
        let user = Uuid::new_v4();
        let tenant = Uuid::new_v4();
        let t = issue("test-secret", user, tenant, "viewer", -3600).unwrap();
        assert!(verify("test-secret", &t).is_err());
    }
}
