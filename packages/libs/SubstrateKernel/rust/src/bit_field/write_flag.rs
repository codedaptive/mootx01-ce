// bit_field/write_flag.rs: write a single-bit flag.

/// Write a single-bit flag at position `bit`. Other bits in the
/// bitmap are preserved. Returns the modified bitmap.
///
/// # Panics
/// Panics if `bit >= 64`.
#[inline]
pub fn write_flag(flag: bool, into_bitmap: i64, bit: u32) -> i64 {
    assert!(bit < 64, "bit_field::write_flag: invalid bit={}", bit);
    if flag {
        into_bitmap | (1i64 << bit)
    } else {
        into_bitmap & !(1i64 << bit)
    }
}
