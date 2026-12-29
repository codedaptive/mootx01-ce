// DrawerStore+tunnelsFrom.swift
//
// `tunnelsFrom`: All non-tombstoned tunnels from a source wing, ordered by filedAt, then id.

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
    /// All non-tombstoned tunnels from a source wing, ordered by filedAt, then id.
    public func tunnelsFrom(wing: String) async throws -> [Tunnel] {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                .eq(Column(table: "tunnels", name: "sourceWing"), .text(wing)),
                .isNull(Column(table: "tunnels", name: "tombstonedAt"))
            ]),
            // Filing order, ties broken by id: a lens walks the tunnels in
            // this order, so it is total and the same in both ports.
            orderBy: [OrderClause(column: Column(table: "tunnels", name: "filedAt"), direction: .ascending),
                      OrderClause(column: Column(table: "tunnels", name: "id"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.tunnelFromRow)
    }

    /// All non-tombstoned tunnels from a source wing/room pair.
    public func tunnelsFrom(wing: String, room: String) async throws -> [Tunnel] {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                .eq(Column(table: "tunnels", name: "sourceWing"), .text(wing)),
                .eq(Column(table: "tunnels", name: "sourceRoom"), .text(room)),
                .isNull(Column(table: "tunnels", name: "tombstonedAt"))
            ]),
            // Filing order, ties broken by id: a lens walks the tunnels in
            // this order, so it is total and the same in both ports.
            orderBy: [OrderClause(column: Column(table: "tunnels", name: "filedAt"), direction: .ascending),
                      OrderClause(column: Column(table: "tunnels", name: "id"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.tunnelFromRow)
    }
}
