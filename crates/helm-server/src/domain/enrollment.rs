//! Enrollment flow: validate token, sign CSR, mint device row.

use sha2::{Digest, Sha256};

pub fn hash_token(token: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(token.as_bytes());
    h.finalize().into()
}
