// BitField+MaskedEquals.swift: masked field equality.

extension BitField {
    // MARK: - Masked equality

    /// Test whether the bit-field selected by `mask` in `bitmap`
    /// equals `expected`. Equivalent to `(bitmap & mask) == expected`.
    ///
    /// Per cookbook F18.2b, kit-level field-equality checks on packed
    /// bitmaps route through this primitive. It is the conformance
    /// primitive `bit_field_masked_equals` (cookbook §18.2).
    ///
    /// Semantics: `mask` and `expected` MUST share the same bit range
    /// (caller invariant — `expected` is already shifted into the
    /// field's position). If `expected` has bits set outside `mask`,
    /// the result is `false` for every `bitmap` (natural semantics of
    /// `(bitmap & mask) == expected`); preserved so callers can assert
    /// "no extra bits set, field exactly equals X."
    ///
    /// No precondition on the parameter values: any Int64 inputs are
    /// well-defined. Negative Int64 values follow the standard
    /// two's-complement bitwise AND.
    ///
    /// - Parameters:
    ///   - bitmap: the full Int64 bitmap.
    ///   - mask: bitmask isolating the field.
    ///   - expected: expected post-mask value, aligned to the field's
    ///     position (not pre-shifted; `mask` and `expected` share the
    ///     same bit range).
    ///
    /// Example:
    /// ```
    /// // A 4-bit field at bits 0–3, tested for equality with 3.
    /// if BitField.maskedEquals(adjective, mask: 0xF, expected: 3) { ... }
    /// ```
    @inlinable
    public static func maskedEquals(_ bitmap: Int64,
                                    mask: Int64,
                                    expected: Int64) -> Bool {
        return (bitmap & mask) == expected
    }
}
