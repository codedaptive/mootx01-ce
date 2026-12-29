// Data+Chunks.swift
//
// `Data.chunks(ofSize:)`: splits a blob into storage parts (used by
// `BasisStore.writeBasisInto`).

import Foundation

// MARK: - Data chunking helper

extension Data {
    /// Split the receiver into sequential slices of at most `size` bytes each.
    /// An empty Data yields a single empty slice (preserving the invariant that
    /// there is always at least one storage part per basis). A Data whose
    /// byte-count divides evenly produces exactly `count / size` slices;
    /// otherwise the final slice contains the remainder bytes.
    func chunks(ofSize size: Int) -> [Data] {
        precondition(size > 0, "chunk size must be positive")
        if isEmpty { return [Data()] }
        var result: [Data] = []
        var offset = startIndex
        while offset < endIndex {
            let end = index(offset, offsetBy: size, limitedBy: endIndex) ?? endIndex
            result.append(self[offset..<end])
            offset = end
        }
        return result
    }
}
