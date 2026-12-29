// DrawerStore+listWings.swift
//
// `listWings`: Wing-level taxonomy: one WingSummary per active wing node.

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
    /// Wing-level taxonomy: one WingSummary per active wing node.
    /// Counts non-tombstoned drawers per wing by querying room nodes
    /// under each wing node and counting drawers by parent_node_id.
    public func listWings() async throws -> [WingSummary] {
        // Get all active wing nodes (depth=1).
        let wingRows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .eq(Column(table: "nodes", name: "depth"), .int(1)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        )
        var result: [WingSummary] = []
        for wingRow in wingRows {
            let wingId = Self.string(wingRow["id"])
            let wingName = Self.string(wingRow["display_name"])
            // Room nodes under this wing.
            let roomRows = try await storage.rowStore.query(
                table: "nodes",
                where: .and([
                    .idEq(Column(table: "nodes", name: "parent_id"), wingId),
                    .eq(Column(table: "nodes", name: "depth"), .int(2)),
                    .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
                ])
            )
            let roomIds = roomRows.map { Self.string($0["id"]) }
            var drawerCount = 0
            if !roomIds.isEmpty {
                // Rooms and their chests (ADR-026): a wing's count is its subtree.
                let parents = roomIds + (try await chestNodeIds(roomNodeIds: roomIds))
                let drawerRows = try await storage.rowStore.queryIn(
                    table: "drawers",
                    column: Column(table: "drawers", name: "parent_node_id"),
                    // Each parent in both stored spellings (LOCUSKIT_SPEC § ID binding).
                    values: LocusID.spellings(parents).map { TypedValue.text($0) },
                    extra: .isNull(Column(table: "drawers", name: "tombstonedAt")))
                drawerCount = drawerRows.count
            }
            result.append(WingSummary(
                name: wingName,
                drawerCount: drawerCount,
                roomCount: roomIds.count
            ))
        }
        return result.sorted { $0.name < $1.name }
    }
}
