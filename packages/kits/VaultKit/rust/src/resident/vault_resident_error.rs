//! `VaultResidentError`: the resident service's errors.

use std::fmt;

/// An error from the resident vault service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultResidentError {
    /// The vault root is missing or is not a directory; `start` returns it.
    VaultNotFound { path: String },
    /// A poll interval is below 1 second; `VaultResidentService::start` and
    /// `VaultWatcher::start` return it before starting anything. `setting` is
    /// "vault poll interval" or "estate poll interval".
    InvalidPollInterval { setting: String, seconds: i64 },
}

impl fmt::Display for VaultResidentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VaultNotFound { path } => {
                write!(f, "VaultResidentService: vault directory not found at '{path}'")
            }
            Self::InvalidPollInterval { setting, seconds } => {
                write!(
                    f,
                    "VaultResidentService: the {setting} must be at least 1 second (got {seconds})"
                )
            }
        }
    }
}

impl std::error::Error for VaultResidentError {}
