// BulkIngestTests+SingleAddAndBulkImport.swift
//
// BulkIngestTests: a single-add loop equals one build, a bulk import bounds its sidecar writes by
// batches, and a single-add loop defers sidecar writes until flush. The suite: BulkIngestTests.swift;
// its helpers: BulkIngestTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    /// The encode lane's shape: one `addPayload` per drawer, hundreds of
    /// times, over a sidecar-backed store, with some replacements. The array,
    /// its partition table and both indexes at the end equal one build from
    /// the same final records.
    @Test func singleAddLoopEqualsOneBuild() async throws {
        let dbURL = sqliteURL(), sideURL = sidecarURL(), dbURL2 = sqliteURL(), sideURL2 = sidecarURL()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: sideURL)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        let n = 200
        var final: [Int: VectorPayloadInput] = [:]
        for i in 0..<n {
            let input = binaryInput(i, now: now)
            try await store.addPayload(itemID: input.itemID, vectorIndex: input.vectorIndex, payload: input.payload,
                                       modelID: input.modelID, modelVersion: input.modelVersion, filedAt: now)
            final[i] = input
            if i % 5 == 4 {
                // Re-add an earlier record: a replacement at the same position.
                let again = binaryInput(i - 3, now: now)
                try await store.addPayload(itemID: again.itemID, vectorIndex: again.vectorIndex, payload: again.payload,
                                           modelID: again.modelID, modelVersion: again.modelVersion, filedAt: now)
            }
        }
        try await store.flush()

        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL2, busyTimeout: 5.0)))
        try await storage2.open(schema: VectorStore.schemaDeclaration)
        let reference = VectorStore(storage: storage2, sidecarURL: sideURL2)
        try await reference.addPayloads(final.keys.sorted().map { final[$0]! })

        let snap = await store.snapshotForTesting()
        #expect(snap.modelPartitions == ResidentVectorArray.buildPartitions(keys: snap.keys))
        #expect(snap.liveCount == UInt32(n))
        for i in stride(from: 0, to: n, by: 11) {
            let a = try await store.findNearest(probe: engram(i), modelID: "minilm", limit: 3)
            let b = try await reference.findNearest(probe: engram(i), modelID: "minilm", limit: 3)
            #expect(a.map { "\($0.itemID):\($0.distance)" } == b.map { "\($0.itemID):\($0.distance)" }, "probe \(i)")
        }
    }

    /// Importing N binary vectors through the batch API into a sidecar-backed
    /// store writes the sidecar a bounded number of times: a single batch costs
    /// exactly one sidecar write.
    @Test func bulkImportSidecarWriteCountIsBoundedByBatches() async throws {
        let dbURL = sqliteURL()
        let sideURL = sidecarURL()

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: sideURL)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = 500
        let batch = (0..<n).map { binaryInput($0, now: now) }

        let start = Date()
        try await store.addPayloads(batch)
        let elapsed = Date().timeIntervalSince(start)

        let writes = await store.sidecarWriteCount
        // One batch → the sidecar is written at most a small constant number
        // of times (one append; an extra write only if auto-compaction
        // fires, which it cannot here — no tombstones). The per-row old
        // would be ~2N. Bound generously at a small constant.
        #expect(writes <= 3,
                "sidecar written \(writes) times for one batch of \(n) — expected O(batches), per-row shape would be ~\(2 * n)")
        // Coarse perf bound (e): well within the 3-min watchdog.
        #expect(elapsed < 60, "N=\(n) bulk ingest took \(elapsed)s")
        print("[BULK-INGEST] N=\(n) sidecar-backed batch: writes=\(writes) elapsed=\(String(format: "%.3f", elapsed))s")

        // Results are correct: every item is findable and exact self-match
        // ranks distance 0.
        let probe = engram(7)
        let matches = try await store.findNearest(probe: probe, modelID: "minilm", limit: 1)
        #expect(matches.first?.itemID == "chunk-7")
        #expect(matches.first?.distance == 0)
    }

    /// Contrast proof: the per-row single-add loop produces O(1) sidecar writes
    /// ONLY because of deferral — without a
    /// flush the sidecar is not written per row. With flush at the end the
    /// total is still O(1), not O(N). This demonstrates the single-add path is
    /// also bounded. (Documents the write-behind policy.)
    @Test func singleAddLoopDefersSidecarWritesUntilFlush() async throws {
        let dbURL = sqliteURL()
        let sideURL = sidecarURL()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: sideURL)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = 500
        for i in 0..<n {
            try await store.addVector(itemID: "chunk-\(i)", engram: engram(i),
                                      modelID: "minilm", modelVersion: "1.0.0", filedAt: now)
        }
        // The write-behind single-add path does NOT write the sidecar per
        // row. The only sidecar write before flush is the one-time rebuild
        // on first use (the sidecar was absent, so _ensureIndexBuilt wrote
        // an initial empty/current file). That is O(1), independent of N.
        // A per-row shape would be ~2N, about 1000 writes here.
        let writesBeforeFlush = await store.sidecarWriteCount
        #expect(writesBeforeFlush <= 2,
                "write-behind single-add must not write the sidecar per row; got \(writesBeforeFlush) for N=\(n) (per-row shape would be ~\(2 * n))")
        try await store.flush()
        let writesAfterFlush = await store.sidecarWriteCount
        #expect(writesAfterFlush <= writesBeforeFlush + 1,
                "flush adds at most one sidecar write; got \(writesAfterFlush)")
        print("[BULK-INGEST] single-add loop N=\(n): writes before flush=\(writesBeforeFlush) after flush=\(writesAfterFlush)")
    }
}
