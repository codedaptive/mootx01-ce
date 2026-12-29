// DrawerStore+allDiaryEntries.swift
//
// `allDiaryEntries`: All non-tombstoned diary entries estate-wide, ordered by `filedAt` ascending.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// All non-tombstoned diary entries estate-wide, ordered by `filedAt` ascending.
    ///
    /// The MCP recall surface calls this when no agent-name filter is needed.
    public func allDiaryEntries() async throws -> [DiaryEntry] {
        let rows = try await storage.rowStore.query(
            table: "diary",
            where: .isNull(Column(table: "diary", name: "tombstonedAt")),
            orderBy: [OrderClause(column: Column(table: "diary", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.diaryFromRow)
    }
}
