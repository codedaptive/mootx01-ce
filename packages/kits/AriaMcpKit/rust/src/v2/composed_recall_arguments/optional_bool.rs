use crate::v2::codec::V2DecodeResult;

use super::object::Object;
use super::refuse::refuse;

pub(super) fn optional_bool(object: &Object, key: &str, path: &str) -> V2DecodeResult<Option<bool>> {
    match object.get(key) {
        None => Ok(None),
        Some(value) => value.as_bool().map(Some).ok_or_else(|| refuse(path, "must be a boolean")),
    }
}
