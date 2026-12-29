// HCDDiscriminatingTests+Reload.swift
//
// HNSW reload: empty rows reset the graph; two loads then a full tombstone are safe.
// The suite: HCDDiscriminatingTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HCDDiscriminatingTests {
    // ── Reload with empty rows resets entryPoint ───────────────────

    /// After loading a valid graph, calling `loadFromGraphRows([])` must reset
    /// all state (entryPoint → nil, nodes cleared) so that `hasGraph` returns false.
    ///
    /// The reset runs before the empty-rows guard, so an empty reload clears all state.
    @Test("reload with empty rows resets entryPoint to nil — hasGraph false")
    func emptyReloadClearsState() async throws {
        let idx     = HNSWIndex(seed: 42)
        let modelID = "hcd2-model"

        // Step 1: Load a valid 2-node graph.
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0x00, 0x00, 0x80, 0x3f]),
            1: ("y", [0x00, 0x00, 0x00, 0x3f]),
        ]
        let rows = [
            HNSWIndex.GraphRow(nodeIdx: 0, nodeID: "x", layer: 0,
                               neighboursBlob: Data([0x01, 0x00, 0x00, 0x00]),
                               generation: 0),
            HNSWIndex.GraphRow(nodeIdx: 1, nodeID: "y", layer: 0,
                               neighboursBlob: Data([0x00, 0x00, 0x00, 0x00]),
                               generation: 0),
        ]
        await idx.loadFromGraphRows(rows, nodeBytes: nodeBytes, modelID: modelID,
                                    expectedGeneration: 0)

        let hasBefore = await idx.hasGraph
        #expect(hasBefore, "setup: graph must be resident after loading valid rows")

        // Step 2: Reload with zero rows.
        // The reset block runs before the empty-rows guard, so entryPoint becomes nil.
        await idx.loadFromGraphRows([], nodeBytes: [:], modelID: modelID,
                                    expectedGeneration: 0)

        let hasAfter = await idx.hasGraph
        #expect(!hasAfter,
            "loadFromGraphRows([]) must reset all state; hasGraph must be false after an empty reload on a previously-populated index.")
    }

    // ── Two-load sequence then full tombstone, no crash ───────

    /// After loading a 3-node graph and then reloading with a smaller 1-node
    /// graph, tombstoning the remaining node must result in hasGraph=false.
    ///
    /// The reload resets state first, so the 1-node graph replaces the 3-node one.
    /// tombstone() calls repairEntryPoint(), which finds no live nodes and sets
    /// entryPoint=nil, so hasGraph becomes false.
    @Test("two-load sequence then tombstone all — hasGraph false")
    func twoLoadSequenceThenTombstoneAllIsSafe() async throws {
        let idx     = HNSWIndex(seed: 42)
        let modelID = "hcd3-model"

        // Step 1: Load a 3-node graph.
        let bytes3: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("a", [0x00, 0x00, 0x80, 0x3f]),
            1: ("b", [0x00, 0x00, 0x00, 0x3f]),
            2: ("c", [0x00, 0x00, 0x80, 0x3e]),  // 0.25f LE
        ]
        let rows3 = [
            HNSWIndex.GraphRow(nodeIdx: 0, nodeID: "a", layer: 0,
                               neighboursBlob: Data([0x01, 0x00, 0x00, 0x00]),
                               generation: 0),
            HNSWIndex.GraphRow(nodeIdx: 1, nodeID: "b", layer: 0,
                               neighboursBlob: Data([0x00, 0x00, 0x00, 0x00]),
                               generation: 0),
            HNSWIndex.GraphRow(nodeIdx: 2, nodeID: "c", layer: 0,
                               neighboursBlob: Data([0x00, 0x00, 0x00, 0x00]),
                               generation: 0),
        ]
        await idx.loadFromGraphRows(rows3, nodeBytes: bytes3, modelID: modelID,
                                    expectedGeneration: 0)
        let hasBefore = await idx.hasGraph
        #expect(hasBefore, "setup: 3-node graph must be resident after first load")

        // Step 2: Reload with a 1-node graph.
        // The reset clears all state (nodes, entryPoint) before the new rows are processed.
        let bytes1: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0x00, 0x00, 0x80, 0x3f]),
        ]
        let rows1 = [
            HNSWIndex.GraphRow(nodeIdx: 0, nodeID: "x", layer: 0,
                               neighboursBlob: Data(),
                               generation: 0),
        ]
        await idx.loadFromGraphRows(rows1, nodeBytes: bytes1, modelID: modelID,
                                    expectedGeneration: 0)
        let hasAfterReload = await idx.hasGraph
        #expect(hasAfterReload, "1-node graph must be resident after second load")

        // Step 3: Tombstone the only live node.
        // tombstone() calls repairEntryPoint() → no live nodes →
        //   entryPoint=nil → hasGraph=false.
        await idx.tombstone(itemID: "x")
        let hasFinal = await idx.hasGraph
        #expect(!hasFinal,
            "after tombstoning the only node, hasGraph must be false. Pre-fix tombstone() skips repairEntryPoint(), leaving entryPoint set to the now-dead node.")
    }
}
