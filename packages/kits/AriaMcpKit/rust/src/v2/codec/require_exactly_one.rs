use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::v2_decode_result::V2DecodeResult;
use super::v2_invalid_argument::V2InvalidArgument;

/// Exactly one key of a mutually exclusive group must be present (null counts
/// as present); returns the supplied key. The error carries code
/// `conflicting_arguments`, the RFC 9535 union path, the sorted keys as
/// `allowed`.
pub fn require_exactly_one<'a>(object: &BTreeMap<String, JsonValue>, keys: &[&'a str]) -> V2DecodeResult<&'a str> {
    let supplied: Vec<&'a str> = keys.iter().copied().filter(|key| object.contains_key(*key)).collect();
    if let [key] = supplied.as_slice() {
        return Ok(key);
    }
    let mut sorted: Vec<&str> = keys.to_vec();
    sorted.sort_unstable();
    Err(V2InvalidArgument::new(sorted.join("|"), format!("Provide exactly one of {}.", sorted.join(", ")))
        .code("conflicting_arguments")
        .allowed(sorted.iter().map(|key| (*key).to_owned()))
        .correction("Remove the conflicting argument or provide one required argument."))
}
