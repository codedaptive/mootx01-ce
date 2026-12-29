use crate::v2::codec::V2DecodeResult;

use super::object::Object;
use super::positive::positive;

pub(super) fn optional_positive(object: &Object, key: &str, path: &str) -> V2DecodeResult<Option<i64>> {
    object.get(key).map(|value| positive(value, path)).transpose()
}
