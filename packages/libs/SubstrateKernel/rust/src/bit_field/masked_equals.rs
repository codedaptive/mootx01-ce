// bit_field/masked_equals.rs: masked field-equality test on a packed bitmap.

/// Test whether the bit-field selected by `mask` in `bitmap` equals
/// `expected`. Equivalent to `(bitmap & mask) == expected`.
///
/// Kit-level field-equality checks on packed bitmaps route through
/// this primitive (cookbook §1.4 I-25, §2.8).
///
/// Semantics: `mask` and `expected` MUST share the same bit range
/// (caller invariant — `expected` is already aligned to the field's
/// position). If `expected` has bits set outside `mask`, the result
/// is `false` for every `bitmap`, because `bitmap & mask` cannot carry
/// those bits. The function does not reject that input.
///
/// No assertion on the parameter values: any i64 inputs are
/// well-defined. Negative values follow two's-complement bitwise AND.
///
/// # Example
/// ```
/// use substrate_kernel::bit_field;
/// # let adjective: i64 = 0;
/// // A 4-bit field at bits 0-3, tested for equality with 3.
/// if bit_field::masked_equals(adjective, 0xF, 3) { /* ... */ }
/// ```
#[inline]
pub fn masked_equals(bitmap: i64, mask: i64, expected: i64) -> bool {
    (bitmap & mask) == expected
}
