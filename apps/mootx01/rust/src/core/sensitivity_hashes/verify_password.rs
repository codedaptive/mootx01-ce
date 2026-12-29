//! Checks a password against a stored hash.

use crate::core::derive_hash_error::DeriveHashError;
use crate::core::sensitivity_crypto::constant_time_eq;

use super::constants::{HASH_LEN, SALT_LEN};
use super::derive_hash::derive_hash;

/// Verify `password` against a stored `(salt, hash)` pair: `Ok(true)` on a
/// match, `Ok(false)` on a mismatch, and the `DeriveHashError` when no hash
/// could be derived to compare.
///
/// Uses constant-time comparison from `sensitivity_crypto::constant_time_eq`
/// to prevent a timing oracle.
pub fn verify_password(
    password: &str,
    salt: &[u8; SALT_LEN],
    stored_hash: &[u8; HASH_LEN],
) -> Result<bool, DeriveHashError> {
    Ok(constant_time_eq(&derive_hash(password, salt)?, stored_hash))
}

#[cfg(test)]
#[path = "verify_password_tests.rs"]
mod tests;
