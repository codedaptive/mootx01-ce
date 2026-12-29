use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::object::Object;
use super::refuse::refuse;

pub(super) fn required_number(object: &Object, key: &str, path: &str) -> V2DecodeResult<f64> {
    match object.get(key) {
        None => Err(refuse(path, "is required")),
        Some(JsonValue::Integer(integer)) => Ok(*integer as f64),
        Some(JsonValue::Double(double)) if double.is_finite() => Ok(*double),
        Some(_) => Err(refuse(path, "must be a number")),
    }
}
