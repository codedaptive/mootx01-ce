//! The non-empty, trimmed string argument the move and link decoders share.

use serving_lib::JsonValue;
use crate::v2::codec::{required_string, V2DecodeResult, V2InvalidArgument};

pub(super) fn required_nonempty(object: &std::collections::BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<String> {
    let value = required_string(object, key)?;
    // Empty after trimming is refused; the trimmed value
    // is kept.
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must not be empty.")))
    } else {
        Ok(trimmed.to_owned())
    }
}
