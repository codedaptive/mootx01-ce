//! The result alias every entry point returns.

use crate::MigrationError;

/// Result alias for every entry point in this crate.
pub type MigrationResult<T> = Result<T, MigrationError>;
