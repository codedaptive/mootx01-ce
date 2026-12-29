//! The cipher-status rule.

use crate::{MigrationError, MigrationResult};

/// The cipher-status rule: only exactly `1` passes. NULL, no row and every
/// other value refuse keying that left no codec, including SQLCipher's failed
/// first initialization, before any write. The schema is kept as given.
pub(crate) fn check_cipher_status(status: Option<&str>, schema: &str) -> MigrationResult<()> {
    match status {
        Some("1") => Ok(()),
        _ => Err(MigrationError::CipherInactive { schema: schema.to_string() }),
    }
}
