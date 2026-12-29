//! An I/O error as a `MergeError`.

use super::MergeError;

impl From<std::io::Error> for MergeError {
    fn from(e: std::io::Error) -> Self {
        MergeError::Io(e)
    }
}
