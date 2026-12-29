// DrawerStore+reparentDrawer.swift
//
// `reparentDrawer`: Move a child drawer under a new parent in the outline graph.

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
    /// Move a child drawer under a new parent in the outline graph.
    /// Tombstones the existing `.parent` tunnel from `childId` (if
    /// any) and creates a new one pointing at `newParentId` with
    /// the given `orderKey`. Pass `nil` for `newParentId` to make
    /// the child an outline root.
    public func reparentDrawer(
        _ childId: String,
        newParentId: String?,
        orderKey: Double,
        wing: String,
        room: String,
        addedBy: String,
        now: Date
    ) async throws {
        // Tombstone the existing parent tunnel for this child.
        let existing = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                .eq(Column(table: "tunnels", name: "kind_id"),
                     .int(Int64(TunnelKind.parent.rawValue))),
                .idEq(Column(table: "tunnels", name: "sourceDrawerId"), childId),
                .isNull(Column(table: "tunnels", name: "tombstonedAt"))
            ]),
            orderBy: [],
            limit: nil, offset: nil
        )
        for row in existing where LocusID.key(Self.string(row["sourceDrawerId"])).utf8.elementsEqual(LocusID.key(childId).utf8) {
            let oldTunnel = try Self.tunnelFromRow(row)
            _ = try await storage.rowStore.update(
                table: "tunnels",
                values: ["tombstonedAt": .timestamp(now)],
                where: .eq(Column(table: "tunnels", name: "id"),
                           .text(oldTunnel.id))
            )
        }

        // Create the new parent tunnel if newParentId is provided.
        if let parentId = newParentId {
            let tunnel = Tunnel(
                id: UUID().uuidString,
                sourceWing: wing,
                sourceRoom: room,
                sourceDrawerId: childId,
                targetWing: wing,
                targetRoom: room,
                targetDrawerId: parentId,
                label: "parent",
                kind: .parent,
                addedBy: addedBy,
                filedAt: now,
                orderKey: orderKey
            )
            try await addTunnel(tunnel)
        }
    }
}
