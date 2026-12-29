use super::*;

/// The sensitivity field (bits 6-11) of a readable `adjectiveBitmap`; `None`
/// when the row sends none or one that is not an `Int` or `Bitmap`.
fn sensitivity_raw(values: &BTreeMap<String, TypedValue>) -> Option<i64> {
    match values.get(ADJECTIVE) {
        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => Some((bits >> 6) & 0x3F),
        _ => None,
    }
}

/// Whether the row's sensitivity field reads above `ceiling`. An undeclared raw
/// reads as secret (`AdjectiveSensitivity::from_raw`), so it is above every
/// ceiling below secret. A row with no readable `adjectiveBitmap` is not above it.
pub(super) fn exceeds_ceiling(values: &BTreeMap<String, TypedValue>, ceiling: AdjectiveSensitivity) -> bool {
    sensitivity_raw(values).is_some_and(|raw| AdjectiveSensitivity::from_raw(raw).raw_value() > ceiling.raw_value())
}
