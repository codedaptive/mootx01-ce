// EstatePreferenceTable+update.swift — GeniusLocusKit
//
// The read-then-write of one row in one transaction (the table:
// EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

extension EstatePreferenceTable {

    /// Read the row under `key` and upsert the value `transform` makes of it,
    /// in one serializable transaction, creating the table when absent, so no
    /// other write lands between the read and the write. `transform` gets the
    /// stored value (nil when the row is unset or its value is not text); when
    /// it throws, the transaction rolls back and nothing is written. `now`
    /// stamps `updated_at`. It checks no key: the GLK writer that owns `key`
    /// calls it (`GeniusLocusKit.storeFeaturePreference`).
    func update(_ key: String, now: Date, _ transform: @escaping @Sendable (String?) throws -> String) async throws {
        try await ensure()
        let stamp = ISO8601.wholeSecondString(epochMilliseconds: ISO8601.epochMilliseconds(from: now))
        try await storage.transaction(isolation: .serializable) { transaction in
            let rows = try await transaction.rowStore.query(table: Self.tableName,
                where: .eq(Column(table: Self.tableName, name: "key"), .text(key)))
            var stored: String?
            if case .text(let value)? = rows.first?.values["value"] { stored = value }
            _ = try await transaction.rowStore.upsert(table: Self.tableName, values: [
                "key": .text(key), "value": .text(try transform(stored)), "updated_at": .text(stamp)],
                conflictColumns: ["key"])
        }
    }
}
