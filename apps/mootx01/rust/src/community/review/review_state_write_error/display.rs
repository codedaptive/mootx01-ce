//! The text of a `ReviewStateWriteError`: which step failed, then the
//! underlying error's text.

use super::ReviewStateWriteError;
use std::fmt;

impl fmt::Display for ReviewStateWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encode(error) => write!(f, "encode failed: {error}"),
            Self::Io(error) => write!(f, "io failed: {error}"),
        }
    }
}
