// HCDDiscriminatingTests.swift
//
// HNSW compact indices: a tombstone at compact index 0. More cases:
// HCDDiscriminatingTests+Reload.swift, +CorruptRow.swift and +EndpointIdentity.swift.
// Suite fixtures: HCDDiscriminatingTests+Fixtures.swift. Shared fixtures: SynapseKitTestSupport+IndexHNSWCoherence.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite: load and tombstone edge cases

/// Discriminating tests: each one targets a single code path (vector stride past a
/// tombstone, state reset on reload, store-layer row validation, placeholder endpoint
/// identity) and fails if that path regresses.
@Suite("HNSW load and tombstone edge cases", .scratchDirectory)
struct HCDDiscriminatingTests {
    static let modelID    = "hcd-model"

    static let hnswModel  = "hcd-hnsw"

    static let dim        = 8

    static let count      = 20

    static let threshold: UInt32 = 10

    // ── Tombstone at compact index 0 does not suppress search ────

    /// When the first persisted graph node (compact index 0) was deleted
    /// from the `vectors` table before a reload, `loadFromGraphRows` must derive
    /// `vectorStride` from the first non-tombstoned node, so search still returns
    /// live nodes when compact index 0 is a tombstone.
    @Test("tombstone at compact index 0 — search returns live nodes")
    func tombstoneAtIndexZeroDoesNotSuppressSearch() async throws {
        let idx     = HNSWIndex(seed: 42)
        let modelID = "hcd1-model"

        // nodeIdx=0 is absent from nodeBytes: it was deleted from `vectors` before
        // the reload, so `loadFromGraphRows` must insert a tombstone placeholder at
        // compact index 0 rather than `continue`ing (which would shift
        // later indices and mis-wire neighbour edges).
        //
        // nodeIdx=1 and nodeIdx=2 are live 1-dimensional float vectors:
        //   nodeIdx=1 → "live-b" → bytes [0x00, 0x00, 0x80, 0x3f] = 1.0f LE
        //   nodeIdx=2 → "live-c" → bytes [0x00, 0x00, 0x00, 0x3f] = 0.5f LE
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            1: ("live-b", [0x00, 0x00, 0x80, 0x3f]),
            2: ("live-c", [0x00, 0x00, 0x00, 0x3f]),
        ]
        // Neighbour blobs: little-endian Int32 arrays in old nodeIdx space.
        // loadFromGraphRows remaps them through oldToNew before wiring.
        let rows = [
            HNSWIndex.GraphRow(
                nodeIdx:        0,
                nodeID:         "deleted-a",
                layer:          0,
                // Neighbours point to nodeIdx=1 and nodeIdx=2 (old space).
                neighboursBlob: Data([0x01, 0x00, 0x00, 0x00,
                                      0x02, 0x00, 0x00, 0x00]),
                generation:     0
            ),
            HNSWIndex.GraphRow(
                nodeIdx:        1,
                nodeID:         "live-b",
                layer:          0,
                neighboursBlob: Data([0x00, 0x00, 0x00, 0x00]),  // neighbour: nodeIdx=0
                generation:     0
            ),
            HNSWIndex.GraphRow(
                nodeIdx:        2,
                nodeID:         "live-c",
                layer:          0,
                neighboursBlob: Data([0x00, 0x00, 0x00, 0x00]),  // neighbour: nodeIdx=0
                generation:     0
            ),
        ]

        await idx.loadFromGraphRows(rows, nodeBytes: nodeBytes, modelID: modelID,
                                    expectedGeneration: 0)

        let hasGraph = await idx.hasGraph
        #expect(hasGraph, "graph must load successfully even with a tombstone at compact index 0")

        // A tombstone's zero bytes would give stride 0, which search rejects with
        // invalidPayload; the stride comes from the first LIVE node in compact order.
        let results = try await idx.search(probe: [1.0], modelID: modelID, k: 5)

        #expect(!results.isEmpty,
            "search must return live nodes when compact index 0 is a tombstone placeholder. Pre-fix: vectorStride=0 → invalidPayload thrown.")
        #expect(!results.map(\.itemID).contains("deleted-a"),
            "the placeholder tombstone must not appear in search results")
    }
}
