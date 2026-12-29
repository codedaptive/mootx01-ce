// DrawerStore+allLearnedReferences.swift
//
// `allLearnedReferences`: All non-tombstoned learned references estate-wide, ordered by `filedAt`
// ascending.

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
    /// All non-tombstoned learned references estate-wide, ordered by `filedAt` ascending.
    ///
    /// The MCP recall surface calls this when no source catalog filter is
    /// needed.
    public func allLearnedReferences() async throws -> [LearnedReference] {
        let rows = try await storage.rowStore.query(
            table: "learned_references",
            where: .isNull(Column(table: "learned_references", name: "tombstonedAt")),
            orderBy: [OrderClause(column: Column(table: "learned_references", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.learnedReferenceFromRow)
    }
}
