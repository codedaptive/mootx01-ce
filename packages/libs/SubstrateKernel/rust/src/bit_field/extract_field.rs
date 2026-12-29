// bit_field/extract_field.rs: read a width-bit field out of a packed bitmap.

/// Extract a `width`-bit unsigned field from `bitmap` starting at
/// `shift`. Bits above `width` are zero. For `width < 64` the result is
/// non-negative; for `width == 64` it is the raw 64-bit pattern and may
/// be negative as an `i64`.
///
/// # Example
/// ```
/// use substrate_kernel::bit_field;
/// # let adjective: i64 = 0;
/// // Cookbook §2.3: trust at bits 18-23 (6-bit field).
/// let trust_raw = bit_field::extract_field(adjective, 18, 6);
/// // → 0..=63
/// ```
///
/// # Panics
/// Panics if `width == 0`, `width > 64`, or `shift + width > 64`.
#[inline]
pub fn extract_field(bitmap: i64, shift: u32, width: u32) -> i64 {
    assert!(width >= 1 && width <= 64 && shift + width <= 64,
            "bit_field::extract_field: invalid shift={} width={}", shift, width);
    let mask: i64 = if width == 64 { -1 } else { (1i64 << width) - 1 };
    (bitmap >> shift) & mask
}
