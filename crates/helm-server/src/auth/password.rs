use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

pub fn hash(plain: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();
    Ok(argon
        .hash_password(plain.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("hash failed: {e}"))?
        .to_string())
}

pub fn verify(plain: &str, stored: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default()
        .verify_password(plain.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_verify_against_original() {
        let h = hash("hunter2").unwrap();
        assert!(verify("hunter2", &h));
    }

    #[test]
    fn hashes_reject_wrong_password() {
        let h = hash("hunter2").unwrap();
        assert!(!verify("hunter3", &h));
        assert!(!verify("", &h));
    }

    #[test]
    fn two_hashes_of_same_password_differ() {
        // Argon2 uses a random salt; identical inputs must produce different hashes
        // but both must verify. Catches anyone accidentally seeding with a constant salt.
        let a = hash("hunter2").unwrap();
        let b = hash("hunter2").unwrap();
        assert_ne!(a, b);
        assert!(verify("hunter2", &a));
        assert!(verify("hunter2", &b));
    }

    #[test]
    fn malformed_hash_is_rejected_not_panicked() {
        assert!(!verify("anything", "not-a-real-hash"));
        assert!(!verify("anything", ""));
    }
}
