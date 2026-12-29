// DrawerStore+listRooms.swift
//
// `listRooms`: Room-level taxonomy.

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
    /// Room-level taxonomy. When wing is nil, every wing's rooms;
    /// otherwise restricted to that wing. Non-tombstoned only.
    public func listRooms(in wing: String?) async throws -> [RoomSummary] {
        // Get wing nodes to filter by (or all wings).
        let wingPredicate: StoragePredicate
        if let wing {
            let wingLookup = Node.normalizeLookupName(wing)
            wingPredicate = .and([
                .eq(Column(table: "nodes", name: "lookup_name"), .text(wingLookup)),
                .eq(Column(table: "nodes", name: "depth"), .int(1)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        } else {
            wingPredicate = .and([
                .eq(Column(table: "nodes", name: "depth"), .int(1)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        }
        let wingRows = try await storage.rowStore.query(table: "nodes", where: wingPredicate)
        var result: [RoomSummary] = []
        for wingRow in wingRows {
            let wingId = Self.string(wingRow["id"])
            let wingName = Self.string(wingRow["display_name"])
            let roomRows = try await storage.rowStore.query(
                table: "nodes",
                where: .and([
                    .idEq(Column(table: "nodes", name: "parent_id"), wingId),
                    .eq(Column(table: "nodes", name: "depth"), .int(2)),
                    .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
                ])
            )
            for roomRow in roomRows {
                let roomId = Self.string(roomRow["id"])
                let roomName = Self.string(roomRow["display_name"])
                // The room and its chests (ADR-026): a room's count is its subtree.
                let parents = [roomId] + (try await chestNodeIds(roomNodeId: roomId))
                // Each parent in both stored spellings (LOCUSKIT_SPEC § ID binding).
                let drawerRows = try await storage.rowStore.queryIn(
                    table: "drawers",
                    column: Column(table: "drawers", name: "parent_node_id"),
                    values: LocusID.spellings(parents).map { TypedValue.text($0) },
                    extra: .isNull(Column(table: "drawers", name: "tombstonedAt")))
                result.append(RoomSummary(
                    wing: wingName,
                    name: roomName,
                    drawerCount: drawerRows.count
                ))
            }
        }
        return result.sorted { "\($0.wing)\u{0}\($0.name)" < "\($1.wing)\u{0}\($1.name)" }
    }
}
