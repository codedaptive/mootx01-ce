//! The PBKDF2 hash of a password.

use crate::core::derive_hash_error::DeriveHashError;
use crate::core::derive_hash_with_iterations::derive_hash_with_iterations;

use super::constants::{HASH_LEN, PBKDF2_ITERATIONS, SALT_LEN};

/// Derive a PBKDF2-HMAC-SHA256 hash of `password` using `salt`.
///
/// Uses `PBKDF2_ITERATIONS` (260 000 outside unit tests) — the OWASP-recommended minimum for
/// PBKDF2-HMAC-SHA256 as of 2024. The cost is ~3 ms on modern hardware,
/// which is acceptable for a single interactive unlock but meaningful enough
/// to slow a brute-force attack.
///
/// Returns `DeriveHashError::NoDerivedKey` when PBKDF2 yields no key; the
/// compile-time assertion next to the constants keeps the production count
/// from ever doing so.
pub fn derive_hash(password: &str, salt: &[u8; SALT_LEN]) -> Result<[u8; HASH_LEN], DeriveHashError> {
    derive_hash_with_iterations(password, salt, PBKDF2_ITERATIONS)
}

#[cfg(test)]
#[path = "derive_hash_tests.rs"]
mod tests;
