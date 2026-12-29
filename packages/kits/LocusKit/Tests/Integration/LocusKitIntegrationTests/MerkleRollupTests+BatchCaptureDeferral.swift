// codechi:test zit
// MerkleRollupTests+BatchCaptureDeferral.swift
// The batch capture rollup deferral tests of MerkleRollupTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Batch capture defers Merkle rollup

    /// Verify that `captureBatch` does NOT update Merkle roots during the
    /// batch pass — roots stay nil until a subsequent `rollupAllMerkleRoots`
    /// call. This is the key invariant: O(1) rollup cost per batch, not O(N).
    @Test("captureBatch defers Merkle rollup — room root is nil until reindex")
    func batchCaptureDefersMerkleRootUntilReindex() async throws {
        let (estate, _) = try await makeEstate()
        let frames = (1...5).map {
            captureFrame(content: "batch item \($0)")
        }

        let drawers = try await estate.captureBatch(frames, now: Date(timeIntervalSince1970: 1_700_000_000))

        let roomNodeId = UUID(uuidString: drawers[0].parentNodeId)!
        let roomNode = try await estate.nodeStore.getNode(id: roomNodeId)
        // After batch only (no explicit rollup), room root must still be nil.
        #expect(roomNode?.merkleRoot == nil)
    }

    /// `rollupAllMerkleRoots` must produce the same room root as the
    /// incremental per-drawer `rollupMerkleRoots` calls that `capture` fires.
    ///
    /// Validates the alias by running both paths on the same estate: first
    /// individual `capture` calls (incremental), then `rollupAllMerkleRoots`
    /// (full-tree). The full-tree pass must reproduce the same root the
    /// incremental pass already wrote.
    @Test("rollupAllMerkleRoots result matches incremental per-drawer rollup")
    func rollupAllMatchesIncrementalRollup() async throws {
        let (estate, _) = try await makeEstate()
        let now = Date(timeIntervalSince1970: 3_000_000)

        // Capture drawers via individual `capture` (rollup deferred per write).
        var lastDrawer: Drawer?
        var ids: [String] = []
        for i in 1...4 {
            let d = try await estate.capture(captureFrame(content: "item \(i)"), now: Date(timeIntervalSince1970: 1_700_000_000))
            ids.append(d.id)
            lastDrawer = d
        }
        let roomNodeId = UUID(uuidString: lastDrawer!.parentNodeId)!
        // The deferred per-room rollup writes the room root off the write path.
        try await estate.rollupRoomsForDrawers(ids)
        let rootAfterIncremental = try await estate.nodeStore.getNode(id: roomNodeId)?.merkleRoot

        // Full-tree recompute must reproduce the same root.
        try await estate.rollupAllMerkleRoots(now: now)
        let rootAfterRollupAll = try await estate.nodeStore.getNode(id: roomNodeId)?.merkleRoot

        #expect(rootAfterIncremental != nil)
        #expect(rootAfterRollupAll == rootAfterIncremental)
    }

    /// `rollupAllMerkleRoots` must set non-nil, non-empty roots on a
    /// seeded estate, exercising the public alias over `recomputeAllMerkleRoots`.
    @Test("rollupAllMerkleRoots produces non-nil roots for a seeded estate")
    func rollupAllMerkleRootsProducesNonNilRoots() async throws {
        let (estate, _) = try await makeEstate()
        // Seed via individual capture (ensures room/wing/estate nodes exist).
        let d = try await estate.capture(captureFrame(content: "seed"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let roomNodeId = UUID(uuidString: d.parentNodeId)!

        // Zero out the root to verify rollupAll writes a fresh value.
        let now = Date(timeIntervalSince1970: 4_000_000)
        try await estate.rollupAllMerkleRoots(now: now)

        let roomNode = try await estate.nodeStore.getNode(id: roomNodeId)
        #expect(roomNode?.merkleRoot != nil)
        #expect(roomNode?.merkleRoot != MerkleRoot.empty)
    }
}
