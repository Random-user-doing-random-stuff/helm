//! Ed25519 command signing: every command sent to a device is signed.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;

pub struct CommandSigner {
    signing: SigningKey,
}

impl CommandSigner {
    pub fn generate() -> Self {
        let signing = SigningKey::generate(&mut OsRng);
        Self { signing }
    }

    pub fn from_bytes(bytes: &[u8; 32]) -> Self {
        Self {
            signing: SigningKey::from_bytes(bytes),
        }
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing.verifying_key()
    }

    pub fn sign(&self, payload: &[u8]) -> Signature {
        self.signing.sign(payload)
    }
}

pub fn verify(key: &VerifyingKey, payload: &[u8], sig: &Signature) -> bool {
    key.verify(payload, sig).is_ok()
}
