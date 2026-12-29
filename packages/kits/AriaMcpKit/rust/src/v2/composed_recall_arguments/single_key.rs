use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::refuse_allowed::refuse_allowed;

/// An object with exactly one key, from `allowed`: the operator form
/// `{"<operator>": <parameters>}`.
pub(super) fn single_key<'a>(value: &'a JsonValue, path: &str, allowed: &[&str]) -> V2DecodeResult<(&'a str, &'a JsonValue)> {
    let mut sorted: Vec<&str> = allowed.to_vec();
    sorted.sort_unstable();
    let refusal = || refuse_allowed(path, &format!("must be an object with exactly one of: {}", sorted.join(", ")), &sorted);
    let object = value.as_object().ok_or_else(refusal)?;
    match object.iter().next() {
        Some((name, body)) if object.len() == 1 && allowed.contains(&name.as_str()) => Ok((name.as_str(), body)),
        _ => Err(refusal()),
    }
}
