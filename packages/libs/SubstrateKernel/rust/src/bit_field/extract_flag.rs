// bit_field/extract_flag.rs: read a single-bit flag.

/// Extract a single-bit flag at position `bit`.
///
/// # Panics
/// Panics if `bit >= 64`.
#[inline]
pub fn extract_flag(bitmap: i64, bit: u32) -> bool {
    assert!(bit < 64, "bit_field::extract_flag: invalid bit={}", bit);
    ((bitmap >> bit) & 1) == 1
}
