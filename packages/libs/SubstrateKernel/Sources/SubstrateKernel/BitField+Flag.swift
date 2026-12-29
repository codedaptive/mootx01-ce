// BitField+Flag.swift: single-bit flag extract and write.

extension BitField {
    // MARK: - Flag extract/write

    /// Extract a single-bit flag at position `bit`.
    ///
    /// Example:
    /// ```
    /// // Cookbook §2.3 bit 26: dreaming_recalc_required flag.
    /// if BitField.extractFlag(adjective, bit: 26) { ... }
    /// ```
    ///
    /// - Precondition: `0 <= bit < 64`.
    @inlinable
    public static func extractFlag(_ bitmap: Int64, bit: Int) -> Bool {
        precondition(bit >= 0 && bit < 64,
                     "BitField.extractFlag: invalid bit=\(bit)")
        return ((bitmap >> bit) & 1) == 1
    }

    /// Write a single-bit flag at position `bit`. Other bits in the
    /// bitmap are preserved. Returns the modified bitmap.
    ///
    /// - Precondition: `0 <= bit < 64`.
    @inlinable
    public static func writeFlag(_ flag: Bool, into bitmap: Int64, bit: Int) -> Int64 {
        precondition(bit >= 0 && bit < 64,
                     "BitField.writeFlag: invalid bit=\(bit)")
        if flag {
            return bitmap | (Int64(1) << bit)
        } else {
            return bitmap & ~(Int64(1) << bit)
        }
    }
}
