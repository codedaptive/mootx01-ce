// BulkIngestTests+IndexAgreementAndBackPressure.swift
//
// BulkIngestTests: MIH agrees with brute force after a bulk import, a mixed binary and float batch,
// and back-pressure flushes of the deferred buffer. The suite: BulkIngestTests.swift; its helpers:
// BulkIngestTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    // ── (d) MIH==BruteForce still agree across a bulk-imported corpus ────────

    /// After a bulk import that crosses the threshold, the active MIH index
    /// must agree bit-for-bit with the brute-force oracle for a range of
    /// probes and k. This guards the conformance contract through the new
    /// batch build path.
    // slow: 15 asserted seed/k cases include seed 399; ~1.8 s alone (serial runs, 2026-11-05, debug build).
    @Test func mihAgreesWithBruteForceAfterBulkImport() async throws {
        // Two stores over the same logical corpus: one pinned to brute
        // force (huge threshold), one promoted to MIH (low threshold).
        let storageBF = try makeScratchStorage()
        try await storageBF.open(schema: VectorStore.schemaDeclaration)
        let bf = VectorStore(storage: storageBF, sidecarURL: nil, mihThreshold: 1_000_000)

        let storageMIH = try makeScratchStorage()
        try await storageMIH.open(schema: VectorStore.schemaDeclaration)
        let mih = VectorStore(storage: storageMIH, sidecarURL: nil, mihThreshold: 50)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = 400
        let batch = (0..<n).map { binaryInput($0, now: now) }
        try await bf.addPayloads(batch)
        try await mih.addPayloads(batch)

        for seed in [0, 11, 199, 333, 399] {
            for k in [1, 5, 10] {
                let probe = engram(seed)
                let a = try await bf.findNearest(probe: probe, modelID: "minilm", limit: k)
                let b = try await mih.findNearest(probe: probe, modelID: "minilm", limit: k)
                #expect(a.map(\.itemID) == b.map(\.itemID), "seed=\(seed) k=\(k) itemID order")
                #expect(a.map(\.distance) == b.map(\.distance), "seed=\(seed) k=\(k) distances")
            }
        }
    }

    // ── (e) Float lane in a mixed batch builds lazily and matches correctly ──

    /// A batch mixing binary (vector_index 0) and float32 (vector_index 1)
    /// rows under the same item ids: the binary lane is searchable and the
    /// float lane builds lazily and returns matches.
    @Test func mixedBinaryAndFloatBatch() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil, mihThreshold: 1_000_000)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        // Each float vector is unique (the i-th component is large), so the
        // self-match is unambiguous under cosine distance, then vecHash and full key.
        func floatVec(_ i: Int) -> [Float] {
            var v = [Float](repeating: 0.1, count: 8)
            v[i % 8] = Float(i) + 10.0
            return v
        }
        var batch: [VectorPayloadInput] = []
        for i in 0..<50 {
            batch.append(binaryInput(i, now: now))
            batch.append(VectorPayloadInput(
                itemID: "chunk-\(i)", vectorIndex: 1,
                payload: VectorPayload(floats: floatVec(i)),
                modelID: "minilm", modelVersion: "1.0.0", filedAt: now))
        }
        try await store.addPayloads(batch)

        let bin = try await store.findNearest(probe: engram(3), modelID: "minilm", limit: 1)
        #expect(bin.first?.itemID == "chunk-3")

        // Float self-match: probe with chunk-3's exact float vector. Cosine
        // distance 0 to itself, so chunk-3 ranks first.
        let fl = try await store.findNearestFloat(probe: floatVec(3), modelID: "minilm", limit: 3)
        #expect(!fl.isEmpty)
        #expect(fl.first?.itemID == "chunk-3")
    }

    // ── Deferred buffer back-pressure─────────

    /// The memory-only deferred buffer must flush before growing without bound.
    ///
    /// Uses a custom `deferredPendingLimit = 100` so the flush triggers after
    /// 100 records. Sends 300 records in 50-record batches (→ three flush
    /// events during the deferred window). After `publishResidentIndex`, every
    /// seeded item must be retrievable at distance 0.
    ///
    /// This test verifies the `_flushDeferredPending` code path is reachable and
    /// leaves the index in a consistent state.
    @Test func deferredBufferBackPressureFlushesAndStaysCorrect() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Low deferredPendingLimit (100) so flush triggers frequently at
        // small scale. Low mihThreshold to avoid MIH build overhead.
        let store = VectorStore(storage: storage, sidecarURL: nil,
                                mihThreshold: 10_000,
                                deferredPendingLimit: 100)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let total = 300
        let batchSize = 50

        try await store.beginDeferredIndex()

        // Send records in batches of 50; three batches will exceed the limit.
        for start in stride(from: 0, to: total, by: batchSize) {
            let end = min(start + batchSize, total)
            let batch = (start..<end).map { binaryInput($0, now: now) }
            try await store.addPayloads(batch)
        }
        try await store.publishResidentIndex()

        // Every 37th item must be findable at distance 0 after flushed publish.
        for i in stride(from: 0, to: total, by: 37) {
            let results = try await store.findNearest(
                probe: engram(i), modelID: "minilm", limit: 1)
            #expect(results.first?.itemID == "chunk-\(i)",
                    "chunk-\(i) must be findable after back-pressure flush")
            #expect(results.first?.distance == 0,
                    "self-match for chunk-\(i) must be distance 0")
        }
    }
}
