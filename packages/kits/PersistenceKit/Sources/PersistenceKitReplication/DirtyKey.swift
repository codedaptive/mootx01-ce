// DirtyKey.swift
//
// Row identity for the incremental replication dirty-set (§6).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - DirtyKey

/// A (table, primary-key-values) pair that identifies exactly one row
/// in a schema-declared table. The key is the table's declared primaryKey
/// column set; the values are the row's primary key column values at the
/// time the change was observed.
///
/// Ordering is (table, canonicalised-key-string) — deterministic across
/// repeated sync runs for the same dirty set. The sort is load-bearing:
/// two concurrent processes flushing the same dirty set to the same
/// destination will produce the same upsert order, making the resulting
/// transaction deterministic and idempotent.
struct DirtyKey: Sendable, Hashable, Comparable {
    let table: String
    /// Primary key values in column-name order (sorted, so the encoding is stable).
    /// Encoded as a string for hashing and comparison.
    let pkEncoded: String

    /// The raw primary-key column values, preserved for the re-scan query.
    let pkValues: [String: TypedValue]

    init(table: String, pkValues: [String: TypedValue]) {
        self.table = table
        // Encode in column-name order (sorted keys) for stable hashing.
        self.pkEncoded = pkValues.sorted(by: { $0.key < $1.key })
            .map { "\($0.key)=\($0.value)" }
            .joined(separator: ",")
        self.pkValues = pkValues
    }

    static func < (lhs: DirtyKey, rhs: DirtyKey) -> Bool {
        if lhs.table != rhs.table { return lhs.table < rhs.table }
        return lhs.pkEncoded < rhs.pkEncoded
    }
}
