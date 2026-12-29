use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::object::Object;
use super::refuse::refuse;
use super::refuse_allowed::refuse_allowed;

/// An object whose keys are all in `allowed`; an unknown key is refused by
/// its own path (the first in sorted order).
pub(super) fn strict_object<'a>(value: &'a JsonValue, path: &str, allowed: &[&str]) -> V2DecodeResult<&'a Object> {
    let object = value.as_object().ok_or_else(|| refuse(path, "must be an object"))?;
    if let Some(unknown) = object.keys().find(|key| !allowed.contains(&key.as_str())) {
        let mut sorted: Vec<&str> = allowed.to_vec();
        sorted.sort_unstable();
        return Err(refuse_allowed(&format!("{path}.{unknown}"), "is not a known argument", &sorted));
    }
    Ok(object)
}
