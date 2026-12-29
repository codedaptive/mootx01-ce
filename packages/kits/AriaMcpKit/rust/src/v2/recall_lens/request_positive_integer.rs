//! An optional positive-integer argument of a decoded request.
use super::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn request_positive_integer(request: &V2RecallLensRequest, key: &str) -> Option<usize> {
    match request.values.get(key) {
        Some(V2RecallLensValue::Integer(value)) => Some(*value),
        _ => None,
    }
}
