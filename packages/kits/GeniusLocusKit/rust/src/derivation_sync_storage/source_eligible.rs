//! Whether one stored copy of a source drawer may authorize a send: an integer or bitmap `adjectiveBitmap` with tier 0 or 16 and a state other than Rejected or Tombstoned, and no `tombstonedAt`.
use persistence_kit::*;

pub(super) fn source_eligible(source: &StorageRow) -> bool {
    let bitmap = match source.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v, _ => return false,
    };
    let tier = (bitmap >> 6) & 63;
    // Typed decoding maps undeclared raws to Rejected, never send permission.
    let state = locus_kit::adjectives::State::from_raw(bitmap & 63);
    (tier == 0 || tier == 16)
        && !matches!(state, locus_kit::adjectives::State::Rejected | locus_kit::adjectives::State::Tombstoned)
        && matches!(source.get("tombstonedAt"),None|Some(TypedValue::Null))
}
