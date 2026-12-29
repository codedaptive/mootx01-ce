use crate::v2::codec::V2DecodeResult;

use super::object::Object;
use super::refuse::refuse;

pub(super) fn optional_string<'a>(object: &'a Object, key: &str, path: &str) -> V2DecodeResult<Option<&'a str>> {
    match object.get(key) {
        None => Ok(None),
        Some(value) => value.as_str().map(Some).ok_or_else(|| refuse(path, "must be a string")),
    }
}
