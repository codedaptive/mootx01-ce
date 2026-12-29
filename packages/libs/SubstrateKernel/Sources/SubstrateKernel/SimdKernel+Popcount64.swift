// SimdKernel+Popcount64.swift: SimdKernel's popcount64.

extension SimdKernel {
    // MARK: - popcount64

    @inlinable
    public func popcount64(_ x: UInt64) -> Int {
        return x.nonzeroBitCount
    }
}
