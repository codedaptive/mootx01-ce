//! `impl From<String> for V2ReclassifyFdcLowerError`: a failure's cause is `Unavailable`.

use super::V2ReclassifyFdcLowerError;

/// A lower failure that carries only its cause is `Unavailable(cause)`, so the
/// lower's `?` on its estate and coordinator calls keeps the reply opaque and
/// the cause bound for stderr.
impl From<String> for V2ReclassifyFdcLowerError {
    fn from(cause: String) -> Self {
        Self::Unavailable(cause)
    }
}
