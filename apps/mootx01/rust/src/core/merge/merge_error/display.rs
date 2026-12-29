//! The text of a `MergeError`.

use std::fmt;

use super::MergeError;

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MergeError::MalformedConfig { path, detail } => {
                write!(f, "{}: {detail}", path.display())
            }
            MergeError::Io(e) => write!(f, "{e}"),
            MergeError::Json(e) => write!(f, "{e}"),
        }
    }
}
