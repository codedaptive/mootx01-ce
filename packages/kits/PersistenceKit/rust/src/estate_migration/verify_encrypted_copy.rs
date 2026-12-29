//! `verify_encrypted_copy`: compare the plaintext original against the encrypted copy.

use std::path::Path;

use super::{ee_verify_encrypted_copy, VerificationCounts};
use crate::StorageResult;

/// Compare the plaintext original against the encrypted copy.
pub fn verify_encrypted_copy(
    original: &Path,
    encrypted_copy: &Path,
    key: &[u8],
) -> StorageResult<VerificationCounts> {
    ee_verify_encrypted_copy(original, encrypted_copy, key).map_err(crate::encryption::estate_encryption_error)
}
