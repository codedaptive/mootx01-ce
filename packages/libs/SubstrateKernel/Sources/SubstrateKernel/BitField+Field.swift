// BitField+Field.swift: multi-bit field extract and write.

extension BitField {
    // MARK: - Field extract/write

    /// Extract a `width`-bit unsigned field from `bitmap` starting at
    /// `shift`, right-aligned in the result. For `width < 64` the high
    /// bits of the result are zero. For `width == 64` the result is the
    /// raw 64-bit pattern and can be negative as an `Int64`.
    ///
    /// Example:
    /// ```
    /// // Cookbook §2.3: trust at bits 18–23 (6-bit field).
    /// let trustRaw = BitField.extractField(adjective, shift: 18, width: 6)
    /// // → 0..<64
    /// ```
    ///
    /// - Precondition: `0 <= shift`, `1 <= width <= 64`, `shift + width <= 64`.
    @inlinable
    public static func extractField(_ bitmap: Int64, shift: Int, width: Int) -> Int64 {
        precondition(shift >= 0 && width >= 1 && width <= 64 && shift + width <= 64,
                     "BitField.extractField: invalid shift=\(shift) width=\(width)")
        let mask: Int64 = width == 64 ? -1 : ((Int64(1) << width) - 1)
        return (bitmap >> shift) & mask
    }

    /// Write a `width`-bit field `value` into `bitmap` starting at
    /// `shift`. Existing bits in the field are replaced; bits outside
    /// the field are preserved. Returns the modified bitmap.
    ///
    /// Example:
    /// ```
    /// // A 6-bit field at bits 0–5.
    /// let next = BitField.writeField(Int64(newState.rawValue),
    ///                                into: priorBitmap,
    ///                                shift: 0, width: 6)
    /// ```
    ///
    /// - Precondition: `0 <= shift`, `1 <= width <= 64`, `shift + width <= 64`.
    /// - Note: bits in `value` outside the low `width` bits are
    ///   silently truncated. This matches packed-row semantics where
    ///   the field's value space is defined by its width.
    @inlinable
    public static func writeField(_ value: Int64, into bitmap: Int64,
                                  shift: Int, width: Int) -> Int64 {
        precondition(shift >= 0 && width >= 1 && width <= 64 && shift + width <= 64,
                     "BitField.writeField: invalid shift=\(shift) width=\(width)")
        let mask: Int64 = width == 64 ? -1 : ((Int64(1) << width) - 1)
        let cleared = bitmap & ~(mask << shift)
        return cleared | ((value & mask) << shift)
    }
}
