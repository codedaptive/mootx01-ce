// HCCRowValidationTests.swift
//
// Persisted HNSW row validation: layer checks. Node and blob checks:
// HCCRowValidationTests+NodeAndBlobRows.swift. Shared fixtures: SynapseKitTestSupport+IndexHNSWCoherence.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite: persisted row validation

/// loadFromGraphRows validates every row before any allocation is sized from
/// persisted data. A row with a negative layer or one above testHnswMaxPersistedLayer,
/// a negative nodeIdx, or a misaligned or oversized neighbour blob rejects the whole graph:
/// the index stays empty (hasGraph is false) and the caller falls back to exact scan.
@Suite("HNSW persisted row validation", .scratchDirectory)
struct HCCRowValidationTests {
    static let modelID = "hcc-model"

    // ── layer > testHnswMaxPersistedLayer ─────────────────────────────────

    /// A row with layer = 33 (> testHnswMaxPersistedLayer = 32) must cause the whole
    /// graph to be rejected. hasGraph must be false after the call.
    ///
    /// Phase-0 validation rejects the row before any allocation, so hasGraph stays false.
    @Test("row with layer > testHnswMaxPersistedLayer rejects whole graph")
    func hugeLevelRejected() async throws {
        let idx = HNSWIndex(seed: 42)
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0, 0, 0x80, 0x3f])  // 1.0f LE
        ]
        let badRow = HNSWIndex.GraphRow(
            nodeIdx:        0,
            nodeID:         "x",
            layer:          testHnswMaxPersistedLayer + 1,  // 33 — one above the cap
            neighboursBlob: Data(),
            generation:     0  // pre-shadow-swap serving generation; fixture is generation-agnostic
        )
        await idx.loadFromGraphRows([badRow], nodeBytes: nodeBytes, modelID: Self.modelID,
                                    expectedGeneration: 0)

        let hasGraph = await idx.hasGraph
        #expect(!hasGraph,
            "a row with layer=\(testHnswMaxPersistedLayer + 1) must be rejected; the Phase-0 gate must keep hasGraph false")
    }

    // ── negative layer alongside a valid row ──────────────────────────

    /// A row with layer = -1 for a node that also has a valid layer-0 row must
    /// cause the whole graph to be rejected. hasGraph must be false after the call.
    ///
    /// The layer indexes the node's per-layer neighbour array, so a negative
    /// layer that reached the reconstruction phase would index out of bounds.
    /// The valid layer-0 row means a load that skipped the bad row would set
    /// hasGraph=true; the Phase-0 gate is what keeps it false.
    @Test("negative layer row alongside a valid row rejects whole graph")
    func negativeLayerRejected() async throws {
        let idx = HNSWIndex(seed: 42)
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0x00, 0x00, 0x80, 0x3f]),  // 1.0f LE
        ]
        let rows = [
            HNSWIndex.GraphRow(nodeIdx: 0, nodeID: "x", layer: 0, neighboursBlob: Data(), generation: 0),
            HNSWIndex.GraphRow(nodeIdx: 0, nodeID: "x", layer: -1, neighboursBlob: Data(), generation: 0),
        ]
        await idx.loadFromGraphRows(rows, nodeBytes: nodeBytes, modelID: Self.modelID,
                                    expectedGeneration: 0)

        let hasGraph = await idx.hasGraph
        #expect(!hasGraph, "a row with layer=-1 must be rejected; the Phase-0 gate must keep hasGraph false")
    }
}
