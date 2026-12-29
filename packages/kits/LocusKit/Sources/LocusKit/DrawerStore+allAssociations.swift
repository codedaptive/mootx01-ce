// DrawerStore+allAssociations.swift
//
// `allAssociations`: All non-tombstoned associations estate-wide, ordered by `filedAt` ascending.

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
    /// All non-tombstoned associations estate-wide, ordered by `filedAt` ascending.
    ///
    /// The MCP recall surface calls this when no source wing/room filter is
    /// needed.
    public func allAssociations() async throws -> [Association] {
        let rows = try await storage.rowStore.query(
            table: "associations",
            where: .isNull(Column(table: "associations", name: "tombstonedAt")),
            orderBy: [OrderClause(column: Column(table: "associations", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.associationFromRow)
    }
}
