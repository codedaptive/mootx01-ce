use super::*;

pub(super) fn bits(value: Option<&TypedValue>) -> Option<i64> {
    match value {
        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => Some(*bits),
        _ => None,
    }
}
