// DrawerStore+allTunnels.swift
//
// `allTunnels`: All non-tombstoned tunnels across all wings, ordered by filedAt.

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
    /// All non-tombstoned tunnels across all wings, ordered by filedAt.
    /// Used by the dreaming daemon to suppress duplicate proposals: a
    /// candidate endpoint pair that already has a Tunnel is dropped.
    /// Unlike `tunnelsFrom(wing:)` this is estate-wide — the daemon
    /// considers the full association graph, not a single wing.
    public func allTunnels() async throws -> [Tunnel] {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .isNull(Column(table: "tunnels", name: "tombstonedAt")),
            orderBy: [OrderClause(
                column: Column(table: "tunnels", name: "filedAt"),
                direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return try rows.map(Self.tunnelFromRow)
    }
}
