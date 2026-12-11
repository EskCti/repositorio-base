use argon2::password_hash::{
    PasswordHash as PhcPasswordHash, PasswordHasher as _, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use rand::rngs::OsRng;
use rand::RngCore;
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::identity::domain::ports::PasswordHasher;
use crate::modules::identity::domain::{PasswordHash, RawPassword};

/// Implementação de `PasswordHasher` com Argon2id (RN-007).
#[derive(Debug, Default, Clone, Copy)]
pub struct Argon2Hasher;

impl Argon2Hasher {
    pub fn new() -> Self {
        Self
    }
}

impl PasswordHasher for Argon2Hasher {
    fn hash(&self, password: &RawPassword) -> DomainResult<PasswordHash> {
        let mut salt_bytes = [0u8; 16];
        OsRng.fill_bytes(&mut salt_bytes);
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|_| DomainErrors::single("failed to generate password salt"))?;
        let hashed = Argon2::default()
            .hash_password(password.expose_secret().as_bytes(), &salt)
            .map_err(|_| DomainErrors::single("failed to hash password"))?;
        PasswordHash::new(hashed.to_string())
    }

    fn verify(&self, password: &RawPassword, hash: &PasswordHash) -> DomainResult<bool> {
        let parsed = PhcPasswordHash::new(hash.as_str())
            .map_err(|_| DomainErrors::single("invalid password hash"))?;
        Ok(Argon2::default()
            .verify_password(password.expose_secret().as_bytes(), &parsed)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_then_verify_roundtrip() {
        let hasher = Argon2Hasher::new();
        let password = RawPassword::try_new("password123").unwrap();
        let hash = hasher.hash(&password).unwrap();

        assert_ne!(hash.as_str(), "password123");
        assert!(hasher.verify(&password, &hash).unwrap());
    }

    #[test]
    fn verify_rejects_wrong_password() {
        let hasher = Argon2Hasher;
        let hash = hasher
            .hash(&RawPassword::try_new("password123").unwrap())
            .unwrap();
        let wrong = RawPassword::try_new("wrongpassword").unwrap();
        assert!(!hasher.verify(&wrong, &hash).unwrap());
    }

    #[test]
    fn verify_rejects_malformed_hash() {
        let hasher = Argon2Hasher;
        let password = RawPassword::try_new("password123").unwrap();
        let malformed = PasswordHash::new("not-a-phc-hash").unwrap();
        assert!(hasher.verify(&password, &malformed).is_err());
    }
}
