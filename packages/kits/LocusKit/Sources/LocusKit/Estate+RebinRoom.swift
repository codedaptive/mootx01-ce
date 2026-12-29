// Estate+RebinRoom.swift
//
// The room re-bin verb (ADR-026, spec § 12): deals a room's live drawers into chests.

import EngramLib
import Foundation
import PersistenceKit
import SubstrateML
import SubstrateTypes

public extension Estate {

    /// Re-bin a room: every live drawer in the room's subtree is keyed by
    /// its content (ADR-026 D2), sorted, and dealt into ⌈n / fill⌉ chests
    /// named by their low keys; the drawer moves land in one transaction
    /// with one audit event, and chests the deal did not produce are
    /// tombstoned. Idempotent: a second re-bin of an unchanged room moves
    /// nothing and names the same chests with the same derived ids, which
    /// is what lets two synced devices converge (D7). Returns the chest
    /// count. A room with no live drawers ends with no chests.
    ///
    /// The whole deal is computed before anything is written, then every
    /// stamp is drawn: one per chest from the node store's generator (the
    /// chests are node rows, like every wing and room), then the event's
    /// last from the estate clock, `DrawerStore.drawAuditStamp(nowMillis:)`
    /// (SUBSTRATETYPES_SPEC I-28). An exhausted generator of either kind
    /// (`LocusKitError.hlcCounterExhausted`) refuses with nothing written.
    /// The chest nodes are created before the move transaction, so
    /// a failed transaction can leave an empty chest behind; the next re-bin
    /// reuses or tombstones it, and an empty chest changes no read.
    @discardableResult
    func rebinRoom(wing: String, room: String, now: Date) async throws -> Int {
        guard let roomNode = try await existingRoomNode(wing: wing, room: room) else {
            throw LocusKitError.invalidContent("rebinRoom: room \(wing)/\(room) does not exist")
        }
        let drawers = try await store.drawersIn(wing: wing, room: room)
        var deal: [(name: String, chestId: UUID, drawerIds: [String])] = []
        // Two deals: the visible drawers and the hidden (restricted or
        // secret) ones, each into chests of its own class, so a hidden
        // drawer never decides which chest a visible drawer lands in
        // (`NodeStore.chestName`).
        for hidden in [false, true] {
            var keyed: [(key: MortonKey, id: String, parent: String)] = drawers
                .filter { Self.isHiddenForPlacement($0.adjectiveSensitivity) == hidden }
                .map { (ChestPlacement.key(ContentFingerprint.fingerprint(of: $0.content)), $0.id, $0.parentNodeId) }
            if keyed.isEmpty { continue }
            // Ties on the key break on the id so the deal is deterministic.
            keyed.sort { $0.key == $1.key ? $0.id < $1.id : $0.key < $1.key }
            let ranges = ChestPlacement.deal(sortedKeys: keyed.map(\.key), fill: ChestPlacement.fill)
            // Identical content gives identical keys; a second range at the
            // same low key is its own chest, named by ordinal.
            var ordinals: [String: Int] = [:]
            var start = 0
            for range in ranges {
                let hex = range.low.hex
                let ordinal = ordinals[hex, default: 0]
                ordinals[hex] = ordinal + 1
                let name = NodeStore.chestName(lowKeyHex: hex, hidden: hidden, ordinal: ordinal)
                let chestId = NodeStore.chestId(roomId: roomNode.id, name: name)
                let moving = keyed[start..<(start + range.count)]
                    .filter { $0.parent != chestId.uuidString }.map(\.id)
                deal.append((name, chestId, moving))
                start += range.count
            }
        }
        let kept = Set(deal.map(\.chestId))
        let chestCount = deal.count

        // Every stamp before the first write: the chests' `createdHlc` from
        // the node store's generator, the audit event's from the estate clock.
        let nowMs = EpochMillis.from(now)
        var chestStamps: [HLC] = []
        for _ in deal {
            try await chestStamps.append(nodeStore.generateHLC(nowMs: nowMs))
        }
        let stamp = try await store.drawAuditStamp(nowMillis: nowMs)
        for (chest, createdHlc) in zip(deal, chestStamps) {
            _ = try await nodeStore.createChest(roomId: roomNode.id, name: chest.name, now: now,
                                                createdHlc: createdHlc)
        }

        let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
        let zero: (adjective: Int64, operational: Int64, provenance: Int64) = (0, 0, 0)
        let anchor = SubstrateTypes.LatticeAnchor.udc("000")
        let event = AuditEvent(
            estateUuid: estateUUID,
            rowId: roomNode.id,
            hlc: stamp,
            verb: Self.chestRebinVerb,
            beforeBitmaps: zero,
            afterBitmaps: zero,
            beforeLatticeAnchor: anchor,
            afterLatticeAnchor: anchor,
            actor: changedBy.isEmpty ? "estate" : changedBy,
            reason: "room=\(wing)/\(room) drawers=\(drawers.count) chests=\(chestCount)")
        // The closure is @Sendable: hand it an immutable copy of the plan.
        let plan = deal.map { (chestId: $0.chestId, drawerIds: $0.drawerIds) }
        try await store.storage.transaction(isolation: .serializable) { txn in
            for (chestId, drawerIds) in plan where !drawerIds.isEmpty {
                _ = try await txn.rowStore.update(
                    table: "drawers",
                    values: ["parent_node_id": .text(chestId.uuidString)],
                    where: .in(Column(table: "drawers", name: "id"), drawerIds.map { .text($0) })) // id-binding: stored-row key; rows read into rebin plan
            }
            try await txn.auditLog.append(event)
        }
        for chest in try await nodeStore.activeChests(roomId: roomNode.id) where !kept.contains(chest.id) {
            _ = try await nodeStore.tombstoneNode(id: chest.id, now: now)
        }
        // ADR-027 D1: every chest carries its own root and the room folds
        // them. The deal moved drawers between chests, so each kept chest's
        // stored root is recomputed here and the room, wing and estate roots
        // rolled up over them; an incremental rollup after a later write
        // then folds current sibling roots, never empty or stale ones.
        for chestId in kept {
            let root = try await computeChestMerkleRoot(chestNodeId: chestId)
            try await nodeStore.updateMerkleRoot(nodeId: chestId, merkleRoot: root, now: now)
        }
        try await rollupMerkleRoots(containerNodeId: roomNode.id, now: now)
        return chestCount
    }
}
