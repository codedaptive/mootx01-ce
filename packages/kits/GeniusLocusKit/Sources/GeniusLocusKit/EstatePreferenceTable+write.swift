// EstatePreferenceTable+write.swift — GeniusLocusKit
//
// The plain row write (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

extension EstatePreferenceTable {

    package func write(_ rows: [(String, String)], now: Date) async throws {
        try await ensure()
        let stamp = ISO8601.wholeSecondString(epochMilliseconds: ISO8601.epochMilliseconds(from: now))
        try await storage.transaction(isolation: .serializable) { transaction in
            for (key, value) in rows {
                _ = try await transaction.rowStore.upsert(table: Self.tableName, values: [
                    "key": .text(key), "value": .text(value), "updated_at": .text(stamp)],
                    conflictColumns: ["key"])
            }
        }
    }
}
