// DrawerStore+drawersIn.swift
//
// `drawersIn`: All non-tombstoned drawers filed directly under one container node, a room or a
// chest, in the room read's order (ADR-026, spec § 12): `eventTime`, `content`, then `id`, with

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
    /// All non-tombstoned drawers filed directly under one container node,
    /// a room or a chest, in the room read's order (ADR-026, spec § 12):
    /// `eventTime`, `content`, then `id`, with ids compared case-insensitively
    /// by an in-memory sort after the statement, as `liveDrawerRows` does.
    /// The per-chest read the anomaly sweep scores from; a room read is the
    /// union of these over the room and its chests.
    public func drawersIn(parentNodeId: String) async throws -> [Drawer] {
        let (rows, _) = try await storage.rowStore.querySkipCorrupt(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "parent_node_id"), parentNodeId),
                .isNull(Column(table: "drawers", name: "tombstonedAt"))
            ]),
            orderBy: [
                OrderClause(column: Column(table: "drawers", name: "eventTime"), direction: .ascending),
                OrderClause(column: Column(table: "drawers", name: "content"), direction: .ascending),
                OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending),
            ],
            limit: nil, offset: nil, columns: nil
        )
        let ordered = rows.sorted { Self.rowPrecedesInRoomReadOrder($0, $1) }
        return try decodeDrawerRowsResilient(ordered, scan: "drawersIn(parentNodeId:)")
    }

    /// All non-tombstoned drawers in a wing/room pair, in the room read's
    /// order (`eventTime`, `content`, then `id`; see `liveDrawerRows`).
    ///
    /// Resolves via the node tree: finds the room node by lookup_name
    /// under the wing node, then queries drawers by parent_node_id.
    ///
    /// Telemetry: emits `locuskit.drawer.query_latency_ms` and
    /// `locuskit.drawer.query_result_count` (tag: query="wing_room") when
    /// monitoring is enabled.
    public func drawersIn(wing: String, room: String) async throws -> [Drawer] {
        let startTs = Date().timeIntervalSince1970
        let roomNodeId = try await roomNodeId(wingName: wing, roomName: room)
        guard let roomNodeId else {
            emitDrawerQuery(
                start: startTs, end: Date().timeIntervalSince1970,
                resultCount: 0, estateTag: estateUuid.uuidString, queryLabel: "wing_room")
            return []
        }
        // The room's subtree: drawers parented to the room itself (a room never
        // re-binned) and to every chest under it (ADR-026, spec § 12).
        let parents = [roomNodeId] + (try await chestNodeIds(roomNodeId: roomNodeId))
        // Each parent in both stored spellings (LOCUSKIT_SPEC § ID binding).
        let rows = try await liveDrawerRows(parentedBy: LocusID.spellings(parents).map { TypedValue.text($0) })
        let result = try decodeDrawerRowsResilient(rows, scan: "drawersIn(wing:room:)")
        emitDrawerQuery(
            start: startTs, end: Date().timeIntervalSince1970,
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "wing_room"
        )
        return result
    }

    /// All non-tombstoned drawers in a wing, in the room read's order
    /// (`eventTime`, `content`, then `id`; see `liveDrawerRows`).
    ///
    /// Resolves via the node tree: finds the wing node by lookup_name,
    /// then finds all room nodes under it, then queries drawers by
    /// parent_node_id IN (room node IDs).
    ///
    /// Telemetry: emits `locuskit.drawer.query_latency_ms` and
    /// `locuskit.drawer.query_result_count` (tag: query="wing") when
    /// monitoring is enabled.
    public func drawersIn(wing: String) async throws -> [Drawer] {
        let startTs = Date().timeIntervalSince1970
        let roomNodeIds = try await roomNodeIdsInWing(wingName: wing)
        guard !roomNodeIds.isEmpty else {
            emitDrawerQuery(
                start: startTs, end: Date().timeIntervalSince1970,
                resultCount: 0, estateTag: estateUuid.uuidString, queryLabel: "wing")
            return []
        }
        // The wing's subtree: its rooms and every chest under them (ADR-026).
        let parents = roomNodeIds + (try await chestNodeIds(roomNodeIds: roomNodeIds))
        // Each parent in both stored spellings (LOCUSKIT_SPEC § ID binding).
        let rows = try await liveDrawerRows(parentedBy: LocusID.spellings(parents).map { TypedValue.text($0) })
        let result = try decodeDrawerRowsResilient(rows, scan: "drawersIn(wing:)")
        emitDrawerQuery(
            start: startTs, end: Date().timeIntervalSince1970,
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "wing"
        )
        return result
    }
}
