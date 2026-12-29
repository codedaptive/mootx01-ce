// BitField+BulkAtomics.swift: popcount, Hamming distance and XOR-fold.

extension BitField {
    // MARK: - Bulk-friendly atomics

    /// Hamming weight (population count) of `value` — the number of
    /// 1-bits. Wraps Swift's `nonzeroBitCount` for the unsigned bit
    /// pattern so behavior on negative `Int64` values is well-defined
    /// (counts all 64 bit positions including the sign bit).
    @inlinable
    public static func popcount(_ value: Int64) -> Int {
        return UInt64(bitPattern: value).nonzeroBitCount
    }

    /// Hamming distance between two bitmaps — the number of bit
    /// positions where they differ. `hammingDistance(a, b) == popcount(a ^ b)`.
    @inlinable
    public static func hammingDistance(_ a: Int64, _ b: Int64) -> Int {
        return popcount(a ^ b)
    }

    /// XOR-fold a sequence of bitmaps — the running XOR over all
    /// values, starting from zero. Used by audit-log reconstruction
    /// (cookbook §5.5) where the row's current bitmap is the XOR of
    /// every delta applied since capture, and by fingerprint-builder
    /// patterns that compose bit patterns by alternating set/unset.
    ///
    /// Empty sequence returns 0 (the XOR identity).
    @inlinable
    public static func xorFold<S: Sequence>(_ values: S) -> Int64 where S.Element == Int64 {
        return values.reduce(0, ^)
    }
}
