// DrawerStore+tunnelsTo.swift
//
// `tunnelsTo`: All non-tombstoned tunnels to a target wing.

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
    /// All non-tombstoned tunnels to a target wing.
    public func tunnelsTo(wing: String) async throws -> [Tunnel] {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                .eq(Column(table: "tunnels", name: "targetWing"), .text(wing)),
                .isNull(Column(table: "tunnels", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(column: Column(table: "tunnels", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.tunnelFromRow)
    }
}
