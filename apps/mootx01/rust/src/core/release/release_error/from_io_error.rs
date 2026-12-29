//! An I/O error as a `ReleaseError`.

use super::ReleaseError;

impl From<std::io::Error> for ReleaseError {
    fn from(e: std::io::Error) -> Self {
        ReleaseError::Io(e)
    }
}
