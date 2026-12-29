// Estate+MerkleRollup.swift
//
// Merkle content-integrity rollup: room → wing → estate.
//
// The rollup is called explicitly — not automatically after each drawer
// write. Current capture paths defer it. When invoked, it recomputes
// the affected subtree bottom-up:
//   1. Chest roots, when the write landed in a chest, then the room root over
//      the room's direct drawers and its chests' roots.
//   2. Wing root: MerkleHash.interior over the wing's room roots.
//   3. Estate root: MerkleHash.interior over the wing roots.
//
// The dirty-chain strategy limits recomputation to the changed subtree
// (one room, one wing, one estate). The full-recompute verb
// (recomputeAllMerkleRoots) does a bottom-up scan of every room.
//
// Content hashes are read from the `content_hash` column when stored
// (by the hash-on-write hook). For rows without a stored hash (NULL),
// a leaf hash is computed on-demand from the drawer's content.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateLib
import SubstrateTypes
import SubstrateKernel

// MARK: - Incremental rollup

extension Estate {

    /// Roll up the Merkle roots of the rooms the given drawers live in, each room
    /// exactly once (coalesced), using the room's drawers' latest `filedAt` as the
    /// deterministic `now`.
    ///
    /// This is the deferred, off-the-capture-path rollup. Capture does not roll up
    /// inline: that is O(room) per write, O(N²) for a bulk import. The encode drain
    /// worker hands this method the drawer ids it just drained, and the touched rooms
    /// roll up here, off the write path and coalesced. Ids that do not resolve to a
    /// live drawer are skipped (for example the queue wake marker). Each room's `now`
    /// comes from its own drawers' `filedAt`, never a wall clock.
    public func rollupRoomsForDrawers(_ drawerIds: [String]) async throws {
        try await rollupContainers(try await rollupContainers(forDrawers: drawerIds))
    }

    /// The containers `drawerIds` live in, each with the latest `filedAt`
    /// among those drawers: the first half of `rollupRoomsForDrawers`. A
    /// caller that coalesces several batches into one rollup (the encode
    /// drain's rider) gathers these and passes them to `rollupContainers`.
    /// Ids that don't resolve to a drawer are skipped.
    public func rollupContainers(forDrawers drawerIds: [String]) async throws -> [UUID: Date] {
        // container node id → latest filedAt among this batch's drawers in
        // it. The container is the drawer's parent: its chest, or the room
        // when the room holds it directly (ADR-027 D1).
        var containers: [UUID: Date] = [:]
        let drawers = try await store.getDrawers(ids: drawerIds)
        for drawer in drawers {
            guard let container = UUID(uuidString: drawer.parentNodeId) else { continue }
            if let existing = containers[container] {
                if drawer.filedAt > existing { containers[container] = drawer.filedAt }
            } else {
                containers[container] = drawer.filedAt
            }
        }
        return containers
    }

    /// Roll up `containers` (container node id → the `now` its rollup stamps): each
    /// container's chest and room, then every touched wing once, then the estate root
    /// once. The second half of `rollupRoomsForDrawers`; the roots equal a full recompute's.
    public func rollupContainers(_ containers: [UUID: Date]) async throws {
        // Each level once per batch: every touched room, then every touched
        // wing, then the estate root. Rolling the whole chain per container would
        // rehash the estate root, which reads every wing node, once for each
        // container, so a batch of N containers pays N estate-root folds instead
        // of one. Deterministic: a
        // wing's `now` is the latest of its rooms' in this batch, the
        // estate's the latest of the wings'.
        var wings: [UUID: Date] = [:]
        for (container, now) in containers {
            guard let wingNodeId = try await rollupRoomSubtree(containerNodeId: container, now: now) else {
                continue
            }
            if let existing = wings[wingNodeId], existing >= now { continue }
            wings[wingNodeId] = now
        }
        var estateNow: Date?
        for (wing, now) in wings {
            try await rollupWingRoot(wingNodeId: wing, now: now)
            if estateNow.map({ $0 < now }) ?? true { estateNow = now }
        }
        if let estateNow {
            try await rollupEstateRoot(now: estateNow)
        }
    }

    /// The whole chain for one container: its chest and room, its wing, the estate
    /// root. The single-write path, used by withdraw, the expunge scrub
    /// (`rollupScrubbedContainers`) and room rebinning (`rebinRoom`). A drained batch
    /// goes through `rollupRoomsForDrawers`, which folds the wing and estate steps
    /// across the batch.
    public func rollupMerkleRoots(
        containerNodeId: UUID,
        now: Date
    ) async throws {
        guard let wingNodeId = try await rollupRoomSubtree(containerNodeId: containerNodeId, now: now) else {
            return
        }
        try await rollupWingRoot(wingNodeId: wingNodeId, now: now)
        try await rollupEstateRoot(now: now)
    }
}
