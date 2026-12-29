//! `sha256`: SHA-256 of a byte string.

use sha2_0_11::{Digest, Sha256};

/// SHA-256 of `data` (FIPS 180-4).
pub(super) fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

#[cfg(test)] #[path = "sha256_tests.rs"] mod tests;
