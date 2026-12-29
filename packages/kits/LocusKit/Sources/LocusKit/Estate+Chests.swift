import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // MARK: - Chests (ADR-026, spec § 12)

    /// The room node named by wing and room, or nil when either is absent.
    /// Never creates: a read or a re-bin of a room that does not exist is
    /// a caller error, not an occasion to make one.
    func existingRoomNode(wing: String, room: String) async throws -> Node? {
        guard let root = try await nodeStore.rootNode(),
              let wingNode = try await nodeStore.findNode(displayName: wing, parentId: root.id) else {
            return nil
        }
        return try await nodeStore.findNode(displayName: room, parentId: wingNode.id)
    }

    /// The room's active chests with their low keys and live drawer counts,
    /// in key order. Empty for a room that has never been re-binned or does
    /// not exist. A read model: nothing here is stored beyond the chest
    /// node's name.
    func chests(in wing: String, room: String) async throws -> [ChestRange] {
        guard let roomNode = try await existingRoomNode(wing: wing, room: room) else { return [] }
        var ranges: [ChestRange] = []
        for chest in try await nodeStore.activeChests(roomId: roomNode.id) {
            guard let low = MortonKey(hex: NodeStore.chestLowKeyHex(name: chest.displayName)) else {
                throw LocusKitError.invalidContent(
                    "chest \(chest.id) under \(wing)/\(room) is not named by a placement key")
            }
            let count = try await store.storage.rowStore.count(
                table: "drawers",
                where: .and([
                    .idEq(Column(table: "drawers", name: "parent_node_id"), chest.id),
                    .isNull(Column(table: "drawers", name: "tombstonedAt")),
                ]))
            ranges.append(ChestRange(chestNodeId: chest.id.uuidString, lowKey: low, count: count))
        }
        return ranges
    }

    /// The room's containers with live drawer counts, in key order: its
    /// chests, and the room itself first (low key zero) when drawers are
    /// filed directly on it, which is every room never re-binned and, for a
    /// moment, a room a capture reached while a re-bin ran. The unit the
    /// GeniusLocusKit re-bin duty measures against `ChestPlacement.capacity`.
    /// Empty for an absent or empty room.
    func containers(in wing: String, room: String) async throws -> [ChestRange] {
        guard let roomNode = try await existingRoomNode(wing: wing, room: room) else { return [] }
        var ranges: [ChestRange] = []
        let direct = try await store.storage.rowStore.count(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "parent_node_id"), roomNode.id),
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
            ]))
        if direct > 0 {
            ranges.append(ChestRange(chestNodeId: roomNode.id.uuidString,
                                     lowKey: MortonKey(words: [UInt64](repeating: 0, count: 8)), count: direct))
        }
        ranges.append(contentsOf: try await chests(in: wing, room: room))
        return ranges
    }

    /// The count of live (not tombstoned) drawers filed directly under one
    /// container, a room or a chest, by its id in either stored spelling: one
    /// indexed `COUNT`, the per-container figure `containers(in:room:)` reports,
    /// without listing the room's other containers.
    func liveDrawerCount(containerNodeId: String) async throws -> Int {
        try await store.storage.rowStore.count(
            table: "drawers",
            where: .and([
                // The container id in either stored spelling (SPEC § ID binding).
                .idEq(Column(table: "drawers", name: "parent_node_id"), containerNodeId),
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
            ]))
    }

    /// The live drawers filed directly under one container, a room or a
    /// chest (spec § 12). The per-container read the anomaly sweep scores.
    func drawersIn(containerNodeId: String) async throws -> [Drawer] {
        try await store.drawersIn(parentNodeId: containerNodeId)
    }

    /// A restricted or secret drawer is dealt into hidden chests and placed
    /// only among them (`NodeStore.placementParent`). The adjective
    /// sensitivity (bits 6–11 of the adjective bitmap) is the field the
    /// read-side containment gate (`SensitivityFilteredStorage`) enforces,
    /// so it is the one that decides what an ungranted caller can see and
    /// therefore the one placement keys on.
    static func isHiddenForPlacement(_ sensitivity: AdjectiveSensitivity) -> Bool {
        sensitivity == .restricted || sensitivity == .secret
    }
}
