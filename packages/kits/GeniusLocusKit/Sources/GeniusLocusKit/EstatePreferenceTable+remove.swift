// EstatePreferenceTable+remove.swift — GeniusLocusKit
//
// Clears a row (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

extension EstatePreferenceTable {

    /// Clear `row`; a no-op when it is unset or the table is absent.
    ///
    /// - Throws: `JevJudgeSettingError.jevRowNeedsJevSetter` for a Jev row
    ///   (nothing removed): `setJevJudge(clearKey:)` clears the key, audited.
    public func remove(_ row: EstatePreferenceRow) async throws {
        guard !EstatePreferenceRow.jevRows.contains(row) else { throw JevJudgeSettingError.jevRowNeedsJevSetter }
        guard try await exists() else { return }
        _ = try await storage.transaction(isolation: .serializable) { transaction in
            try await transaction.rowStore.delete(table: Self.tableName,
                where: .eq(Column(table: Self.tableName, name: "key"), .text(row.rawValue)))
        }
    }
}
