// DrawerStore+outlineChildren.swift
//
// `outlineChildren`: Children of a parent drawer in the outline graph, sorted by `orderKey`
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
    /// Children of a parent drawer in the outline graph, sorted by
    /// `orderKey` ascending. Returns only active (non-tombstoned)
    /// `.parent` tunnels where `targetDrawerId == parentDrawerId`.
    /// Each returned tunnel's `sourceDrawerId` is a child.
    public func outlineChildren(of parentDrawerId: String) async throws -> [Tunnel] {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                .eq(Column(table: "tunnels", name: "kind_id"),
                     .int(Int64(TunnelKind.parent.rawValue))),
                .idEq(Column(table: "tunnels", name: "targetDrawerId"), parentDrawerId),
                .isNull(Column(table: "tunnels", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(
                column: Column(table: "tunnels", name: "order_key"),
                direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.filter { LocusID.key(Self.string($0["targetDrawerId"])).utf8.elementsEqual(LocusID.key(parentDrawerId).utf8) }.map(Self.tunnelFromRow)
    }
}
