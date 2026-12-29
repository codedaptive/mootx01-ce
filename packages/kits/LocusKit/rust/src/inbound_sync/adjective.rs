use super::*;

pub(super) fn adjective(v: &BTreeMap<String, TypedValue>) -> Option<i64> {
    match v.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => Some(*bits),
        _ => None,
    }
}
