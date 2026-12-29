//! A lens argument boolean carried as a string.

use crate::v2::recall_lens::V2RecallLensRequest;

use super::optional_string;

/// A boolean carried as the string "true" or "false" (case-sensitive, as
/// Swift's `Bool(String)`); any other string is refused.
pub(super) fn string_boolean(request: &V2RecallLensRequest, key: &str, default: bool) -> Result<bool, ()> {
    match optional_string(request, key)? {
        None => Ok(default),
        Some("true") => Ok(true),
        Some("false") => Ok(false),
        Some(_) => Err(()),
    }
}
