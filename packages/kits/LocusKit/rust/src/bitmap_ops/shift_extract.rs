use super::*;

// ---------------------------------------------------------------------------
// Shift-extract
// ---------------------------------------------------------------------------

/// Extract a field value as an integer. Per spec § 7.7: "field value
/// as integer, 1 instruction."
///
/// `shift` aligns the field to bit 0; `mask` is applied AFTER shifting
/// to isolate the field width.
#[inline]
pub fn shift_extract(bitmap: i64, shift: i32, mask: i64) -> i64 {
    // Uses the substrate bit-field primitive. `mask` is low-aligned; width = popcount(mask).
    // A zero mask yields 0.
    if mask == 0 {
        return 0;
    }
    bit_field::extract_field(bitmap, shift as u32, bit_field::popcount(mask) as u32)
}
