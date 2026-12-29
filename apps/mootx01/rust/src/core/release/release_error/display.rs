//! The text of a `ReleaseError`.

use super::ReleaseError;

impl std::fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReleaseError::Network(m) => write!(f, "{m}"),
            ReleaseError::Checksum(m) => write!(f, "{m}"),
            ReleaseError::Io(e) => write!(f, "{e}"),
        }
    }
}
