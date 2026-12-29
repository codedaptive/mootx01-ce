use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::refuse::refuse;

/// An integer of at least 1.
pub(super) fn positive(value: &JsonValue, path: &str) -> V2DecodeResult<i64> {
    value.as_i64().filter(|integer| *integer >= 1).ok_or_else(|| refuse(path, "must be an integer of at least 1"))
}
