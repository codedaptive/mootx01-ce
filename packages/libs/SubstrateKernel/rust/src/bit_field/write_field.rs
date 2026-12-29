// bit_field/write_field.rs: write a width-bit field into a packed bitmap.

/// Write a `width`-bit field `value` into `bitmap` starting at
/// `shift`. Existing bits in the field are replaced; bits outside
/// the field are preserved. Bits of `value` at or above `width` are
/// discarded (masked off), not rejected. Returns the modified bitmap.
///
/// # Example
/// ```
/// use substrate_kernel::bit_field;
/// # let new_state_raw: i64 = 0;
/// # let prior_bitmap: i64 = 0;
/// // Cookbook §2.3: state at bits 0-5 (6-bit field).
/// let next = bit_field::write_field(new_state_raw, prior_bitmap, 0, 6);
/// ```
///
/// # Panics
/// Panics if `width == 0`, `width > 64`, or `shift + width > 64`.
#[inline]
pub fn write_field(value: i64, into_bitmap: i64, shift: u32, width: u32) -> i64 {
    assert!(width >= 1 && width <= 64 && shift + width <= 64,
            "bit_field::write_field: invalid shift={} width={}", shift, width);
    let mask: i64 = if width == 64 { -1 } else { (1i64 << width) - 1 };
    let cleared = into_bitmap & !(mask << shift);
    cleared | ((value & mask) << shift)
}
