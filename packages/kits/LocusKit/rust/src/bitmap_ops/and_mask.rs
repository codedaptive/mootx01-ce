// ---------------------------------------------------------------------------
// AND-with-mask
// ---------------------------------------------------------------------------

/// Test whether the field at `mask` equals `expected`.
/// Compiles to: `(bitmap & mask) == expected`.
/// Per spec § 7.7: "field equality on contiguous fields, 1 instruction."
///
/// `expected` is already aligned to the field's position (i.e. NOT
/// pre-shifted; the `mask` and `expected` share the same bit range).
#[inline]
pub fn and_mask(bitmap: i64, mask: i64, expected: i64) -> bool {
    (bitmap & mask) == expected
}
