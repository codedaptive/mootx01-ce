//! A JSON error as a `MergeError`.

use super::MergeError;

impl From<serde_json::Error> for MergeError {
    fn from(e: serde_json::Error) -> Self {
        MergeError::Json(e)
    }
}
