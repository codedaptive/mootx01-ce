// HCCRowValidationTests+NodeAndBlobRows.swift
//
// Persisted HNSW row validation: node index and neighbour blob checks.
// The suite: HCCRowValidationTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HCCRowValidationTests {
    // ── negative nodeIdx alongside valid rows ─────────────────────────

    /// A row with nodeIdx = -1, present alongside two valid rows, must cause the
    /// whole graph to be rejected. hasGraph must be false after the call.
    ///
    /// The Phase-0 gate checks `row.nodeIdx >= 0` and rejects the whole graph on a
    /// negative index, even though the other two rows are valid.
    ///
    /// nodeIdx=0 and nodeIdx=1 carry valid nodeBytes, so a load that skipped the bad
    /// row would set hasGraph=true; the gate is what keeps it false.
    @Test("negative nodeIdx row alongside valid rows rejects whole graph")
    func negativeNodeIdxRejected() async throws {
        let idx = HNSWIndex(seed: 42)
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0x00, 0x00, 0x80, 0x3f]),  // 1.0f LE
            1: ("y", [0x00, 0x00, 0x00, 0x3f]),  // 0.5f LE
        ]
        let rows = [
            HNSWIndex.GraphRow(
                nodeIdx:        -1,          // negative — Phase-0 must reject whole graph
                nodeID:         "bad",
                layer:          0,
                neighboursBlob: Data(),
                generation:     0
            ),
            HNSWIndex.GraphRow(
                nodeIdx:        0,
                nodeID:         "x",
                layer:          0,
                neighboursBlob: Data(),
                generation:     0
            ),
            HNSWIndex.GraphRow(
                nodeIdx:        1,
                nodeID:         "y",
                layer:          0,
                neighboursBlob: Data(),
                generation:     0
            ),
        ]
        await idx.loadFromGraphRows(rows, nodeBytes: nodeBytes, modelID: Self.modelID,
                                    expectedGeneration: 0)

        let hasGraph = await idx.hasGraph
        #expect(!hasGraph,
            "a nodeIdx=-1 row alongside valid rows must reject the whole graph; pre-fix loaded the valid rows and set hasGraph=true; post-fix Phase-0 gate fires and rejects everything.")
    }

    // ── blob length not divisible by 4 ────────────────────────────────

    /// A row whose neighboursBlob length is not a multiple of 4 bytes must be
    /// rejected. Int32 elements are 4 bytes; a 5-byte blob cannot contain a
    /// whole number of Int32 values — the last partial element is garbage.
    @Test("row with misaligned blob (len % 4 != 0) rejects whole graph")
    func misalignedBlobRejected() async throws {
        let idx = HNSWIndex(seed: 42)
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0, 0, 0x80, 0x3f])
        ]
        let badRow = HNSWIndex.GraphRow(
            nodeIdx:        0,
            nodeID:         "x",
            layer:          0,
            neighboursBlob: Data([0, 0, 0, 0, 0xFF]),  // 5 bytes — not divisible by 4
            generation:     0
        )
        await idx.loadFromGraphRows([badRow], nodeBytes: nodeBytes, modelID: Self.modelID,
                                    expectedGeneration: 0)

        let hasGraph = await idx.hasGraph
        #expect(!hasGraph,
            "a row with 5-byte blob (misaligned) must be rejected; hasGraph must be false")
    }

    // ── blob length exceeds hnswM0 * 4 ────────────────────────────────

    /// A row whose neighboursBlob encodes more than hnswM0 neighbours must be
    /// rejected. Layer 0 has a maximum of hnswM0 = 32 connections; any more is
    /// structurally invalid and could drive unbounded decode in a naive
    /// implementation.
    @Test("row with oversized blob (len > hnswM0 * 4) rejects whole graph")
    func oversizedBlobRejected() async throws {
        let idx = HNSWIndex(seed: 42)
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            0: ("x", [0, 0, 0x80, 0x3f])
        ]
        // hnswM0 = 32 → max blob = 32 * 4 = 128 bytes. Use 132 bytes (33 entries).
        let oversizedBlob = Data(repeating: 0, count: (hnswM0 + 1) * 4)
        let badRow = HNSWIndex.GraphRow(
            nodeIdx:        0,
            nodeID:         "x",
            layer:          0,
            neighboursBlob: oversizedBlob,
            generation:     0
        )
        await idx.loadFromGraphRows([badRow], nodeBytes: nodeBytes, modelID: Self.modelID,
                                    expectedGeneration: 0)

        let hasGraph = await idx.hasGraph
        #expect(!hasGraph,
            "a row with \((hnswM0 + 1) * 4)-byte blob (>\(hnswM0 * 4) max) must be rejected; hasGraph must be false")
    }
}
