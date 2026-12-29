//! Deriving and checking a `TierHash`.

use std::io;

use crate::core::derive_hash_error::DeriveHashError;

use super::super::constants::SALT_LEN;
use super::super::derive_hash::derive_hash;
use super::super::verify_password::verify_password;
use super::TierHash;

impl TierHash {
    /// Derive the stored credential for `password` under `salt`, or the
    /// `DeriveHashError` when no hash could be derived.
    pub fn derive(password: &str, salt: [u8; SALT_LEN]) -> Result<Self, DeriveHashError> {
        Ok(TierHash { salt, hash: derive_hash(password, &salt)? })
    }

    /// Derive the stored credential for `password` under a freshly minted
    /// salt (see `fresh_salt`), or the `DeriveHashError` when no hash could
    /// be derived.
    pub fn for_password(password: &str) -> Result<Self, DeriveHashError> {
        Self::derive(password, fresh_salt())
    }

    /// Constant-time check of `password` against this credential: `Ok(true)`
    /// on a match, `Ok(false)` on a mismatch, and the `DeriveHashError` when
    /// no hash could be derived to compare.
    pub fn verify(&self, password: &str) -> Result<bool, DeriveHashError> {
        verify_password(password, &self.salt, &self.hash)
    }
}

/// Mint a salt for a newly set password.
///
/// A salt has to be unique, not secret: its job is to make one stored hash
/// useless for attacking any other. Unix reads `/dev/urandom`. Where that is
/// absent (Windows) the bytes come from std's `RandomState`, whose SipHash
/// keys are seeded from OS entropy, mixed with the clock and the chunk
/// index; that is unique per call, which is all a salt needs, and keeps the
/// crate free of an RNG dependency (C-1). `service::random_token` uses the
/// same fallback for the mgr control token.
fn fresh_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    if std::fs::File::open("/dev/urandom")
        .and_then(|mut f| io::Read::read_exact(&mut f, &mut salt))
        .is_ok()
    {
        return salt;
    }
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for (index, chunk) in salt.chunks_mut(8).enumerate() {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(nanos);
        hasher.write_usize(index);
        chunk.copy_from_slice(&hasher.finish().to_le_bytes());
    }
    salt
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
