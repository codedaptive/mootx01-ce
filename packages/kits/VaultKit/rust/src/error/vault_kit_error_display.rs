//! `impl fmt::Display for VaultKitError`.

use std::fmt;

use crate::error::VaultKitError;

impl fmt::Display for VaultKitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultKitError::Io(e) => write!(f, "VaultKit I/O error: {e}"),
            VaultKitError::AdapterError(msg) => write!(f, "VaultKit adapter error: {msg}"),
            VaultKitError::ExportTargetExists(path) => {
                write!(f, "VaultKit export target already exists: {path}")
            }
            VaultKitError::SqliteInitializeRefused(e) => write!(f, "{e}"),
            VaultKitError::SeedFileInvalid(msg) => write!(f, "VaultKit seed file invalid: {msg}"),
            VaultKitError::I5Violation(msg) => write!(f, "VaultKit I-5 violation: {msg}"),
            VaultKitError::VerbError(msg) => write!(f, "VaultKit verb error: {msg}"),
            VaultKitError::StorageFailure { verb, class, reason } => {
                write!(f, "VaultKit storage failure: verb '{verb}' failed ({class:?}): {reason}")
            }
            VaultKitError::UnsupportedFormatVersion(v) => {
                write!(f, "VaultKit corpus document: unsupported formatVersion {v}")
            }
            VaultKitError::Serialization(msg) => {
                write!(f, "VaultKit corpus serialization error: {msg}")
            }
            VaultKitError::ExportBrickedEstate { drawer_count, reason } => write!(
                f,
                "VaultKit export aborted — bricked estate ({drawer_count} drawer rows in storage, 0 returned by recall): {reason}"
            ),
        }
    }
}
