//! core/derive_hash_with_iterations.rs — `derive_hash` at an explicit
//! iteration count.

use super::derive_hash_error::DeriveHashError;
use super::sensitivity_hashes::{HASH_LEN, SALT_LEN};

/// `derive_hash` at an explicit iteration count, so the unit tests can reach
/// the no-key case the production count never does.
pub(super) fn derive_hash_with_iterations(
    password: &str,
    salt: &[u8; SALT_LEN],
    iterations: u32,
) -> Result<[u8; HASH_LEN], DeriveHashError> {
    let dk = substrate_kernel::pbkdf2::derive_key(password.as_bytes(), salt, iterations, HASH_LEN)
        .ok_or(DeriveHashError::NoDerivedKey)?;
    <[u8; HASH_LEN]>::try_from(dk.as_slice()).map_err(|_| DeriveHashError::NoDerivedKey)
}

#[cfg(test)]
#[path = "derive_hash_with_iterations_tests.rs"]
mod tests;
