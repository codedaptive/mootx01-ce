//! `export_encrypted_copy`: clone a plaintext estate into a new encrypted database.

use std::path::Path;

use super::ee_export_encrypted_copy;
use crate::StorageResult;

/// Clone the plaintext estate at `source` into a NEW encrypted database.
pub fn export_encrypted_copy(source: &Path, destination: &Path, key: &[u8]) -> StorageResult<()> {
    ee_export_encrypted_copy(source, destination, key).map_err(crate::encryption::estate_encryption_error)
}
