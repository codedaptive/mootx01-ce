//! The gate that refuses a build with no cipher.

use crate::{MigrationError, MigrationResult};

/// Refuses a build with no cipher. `None` (no row, or a NULL) and an empty string
/// both count as no cipher. A build without one would accept `PRAGMA key` and write
/// plaintext, so this gate refuses it before the entry point touches any file.
/// A linked cipher can still leave no codec after keying (SQLCipher's failed first initialization);
/// `require_cipher_active` separately refuses that connection before any write.
pub(crate) fn check_cipher_linked(cipher_version: Option<&str>) -> MigrationResult<()> {
    match cipher_version {
        Some(version) if !version.is_empty() => Ok(()),
        _ => Err(MigrationError::CipherNotLinked),
    }
}
