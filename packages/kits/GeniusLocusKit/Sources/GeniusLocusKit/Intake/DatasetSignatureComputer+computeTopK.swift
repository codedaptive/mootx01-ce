import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

extension DatasetSignatureComputer {
    // MARK: Top-K computation

    /// Derive the top-K most-frequent values for `columnName` from
    /// `sampledRows`.
    ///
    /// Uses only the already-fetched sample — no additional query is issued.
    /// When multiple values tie for the K-th frequency rank, tie-breaking is
    /// by canonical byte representation ascending (same order as the preimage
    /// sort), producing a deterministic K-entry set for any fixed sample.
    ///
    /// - Parameters:
    ///   - columnName: The column to tally. Rows missing this key are skipped
    ///     (treated as absent, not null).
    ///   - sampledRows: Pre-fetched sample rows from `DatasetStore.queryRows`.
    ///   - k: Maximum number of entries to return (`datasetSignatureTopKCount`).
    /// - Returns: Up to `k` (value, frequency) pairs, frequency descending,
    ///   ties broken by canonical bytes ascending.
    static func computeTopK(
        columnName: String,
        sampledRows: [StorageRow],
        k: Int
    ) -> [(value: TypedValue, count: UInt64)] {
        // Tally frequencies using canonical byte representation as the key.
        // Canonical bytes are used (not value equality) for two reasons:
        //   1. TypedValue is not Hashable across all cases.
        //   2. The canonical bytes already encode the type tag, so distinct
        //      types never collide (e.g. .int(1) ≠ .float(1.0)).
        var tally: [ArraySliceKey: (value: TypedValue, count: UInt64)] = [:]
        for row in sampledRows {
            guard let value = row[columnName] else { continue }
            let key = ArraySliceKey(bytes: canonicalValueBytes(value))
            if var existing = tally[key] {
                existing.count += 1
                tally[key] = existing
            } else {
                tally[key] = (value: value, count: 1)
            }
        }
        let sorted = tally.values.sorted { a, b in
            if a.count != b.count { return a.count > b.count }
            return canonicalValueBytes(a.value).lexicographicallyPrecedes(
                canonicalValueBytes(b.value)
            )
        }
        return Array(sorted.prefix(k))
    }
}

// MARK: - ArraySliceKey (private hash helper)

/// Hashable wrapper for `[UInt8]` used as a dictionary key in `computeTopK`.
///
/// Swift does not conform `[UInt8]` to `Hashable` directly usable as a
/// dict key without a wrapper. This type hashes the byte array content.
private struct ArraySliceKey: Hashable {
    let bytes: [UInt8]
}
