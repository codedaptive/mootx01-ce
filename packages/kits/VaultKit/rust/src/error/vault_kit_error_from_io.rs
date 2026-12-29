//! `impl From<std::io::Error> for VaultKitError`.

use crate::error::VaultKitError;

impl From<std::io::Error> for VaultKitError {
    fn from(e: std::io::Error) -> Self {
        VaultKitError::Io(e)
    }
}
