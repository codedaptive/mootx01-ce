//! `verification_counts`: the row counts of the four gated tables.

use std::path::Path;

use super::{ee_verification_counts, VerificationCounts};
use crate::StorageResult;

/// TOTAL row counts of the four gated tables.
pub fn verification_counts(path: &Path, key: Option<&[u8]>) -> StorageResult<VerificationCounts> {
    ee_verification_counts(path, key).map_err(crate::encryption::estate_encryption_error)
}
