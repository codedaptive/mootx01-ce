//! `impl std::error::Error for VaultKitError`.

use crate::error::VaultKitError;

impl std::error::Error for VaultKitError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            VaultKitError::Io(e) => Some(e),
            VaultKitError::SqliteInitializeRefused(e) => Some(e),
            _ => None,
        }
    }
}
