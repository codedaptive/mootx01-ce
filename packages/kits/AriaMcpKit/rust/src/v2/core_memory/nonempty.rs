use crate::v2::codec::{V2DecodeResult, V2InvalidArgument};

/// A value that is empty after trimming whitespace is refused at the key's
/// path; otherwise the trimmed value is returned.
pub(super) fn nonempty<'a>(value: &'a str, key: &str) -> V2DecodeResult<&'a str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must not be empty.")))
    } else {
        Ok(trimmed)
    }
}
