// DrawerStore+activeTunnelsTo.swift
//
// `activeTunnelsTo`: Active non-tombstoned tunnels whose `targetDrawerId` matches `drawerId`.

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
    /// Active non-tombstoned tunnels whose `targetDrawerId` matches `drawerId`.
    ///
    /// Mirror of `activeTunnelsFrom(drawerId:)` for the incoming-edge direction.
    /// Same predicates with every kind named first, so the compound
    /// `idx_tunnels_kind_target_drawer` index on `(kind_id, targetDrawerId)`
    /// serves it.
    public func activeTunnelsTo(drawerId: String) async throws -> [Tunnel] {
        let activeMask: Int64 = 0x38 | Tunnel.isRetiredBit
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                Self.everyTunnelKind,
                .idEq(Column(table: "tunnels", name: "targetDrawerId"), drawerId),
                .isNull(Column(table: "tunnels", name: "tombstonedAt")),
                .bitwiseEq(Column(table: "tunnels", name: "operationalBitmap"),
                           expected: 0,
                           mask: activeMask),
            ]),
            orderBy: [OrderClause(
                column: Column(table: "tunnels", name: "filedAt"),
                direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return try rows.filter { LocusID.key(Self.string($0["targetDrawerId"])).utf8.elementsEqual(LocusID.key(drawerId).utf8) }
            .map(Self.tunnelFromRow).sorted(by: Self.tunnelReadOrder)
    }
}
