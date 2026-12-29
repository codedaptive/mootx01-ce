// BulkIngestTests+MemoryOnlyAndCrash.swift
//
// BulkIngestTests: a sidecar-less bulk import builds once, a memory-only deferred window merges once,
// and a crash before flush recovers from the table. The suite: BulkIngestTests.swift; its helpers:
// BulkIngestTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    // ── (b) Sidecar-less bulk: one index build, not per-row ──────────────────

    /// Sidecar-less (memory-only) bulk import: all results correct after a
    /// single batch, and the batch crosses the MIH threshold so the active
    /// index switches once. Correctness here proves the single-build path
    /// produces the same answers as per-row adds (the MIH==BF gate covers
    /// equality of the two indexes).
    @Test func sidecarlessBulkImportBuildsOnceAndIsCorrect() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Low threshold so the batch promotes to MIH; both indexes must
        // still agree (conformance gate) and findNearest stays exact.
        let store = VectorStore(storage: storage, sidecarURL: nil, mihThreshold: 100)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = 300
        let batch = (0..<n).map { binaryInput($0, now: now) }
        try await store.addPayloads(batch)

        // Every item findable; self-match exact.
        for i in stride(from: 0, to: n, by: 37) {
            let m = try await store.findNearest(probe: engram(i), modelID: "minilm", limit: 1)
            #expect(m.first?.itemID == "chunk-\(i)")
            #expect(m.first?.distance == 0)
        }
        // No sidecar → write count passthrough is 0.
        let writes = await store.sidecarWriteCount
        #expect(writes == 0)
    }

    /// Memory-only deferred-index window (no sidecar): begin → SEVERAL
    /// addPayloads (one per simulated drain pass) → publish must rebuild the
    /// index ONCE and recover every vector. This is the path the CorpusKit
    /// ingest drain exercises in serve (resident array is memory-only). Without
    /// deferral each addPayloads would rebuild; with it, the records accumulate
    /// and publish merges them in one pass.
    @Test func memoryOnlyDeferredWindowMergesAllPassesOnce() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil, mihThreshold: 100)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = 300
        try await store.beginDeferredIndex()
        // Three "drain passes" worth of writes inside one deferred window.
        try await store.addPayloads((0..<100).map { binaryInput($0, now: now) })
        try await store.addPayloads((100..<200).map { binaryInput($0, now: now) })
        try await store.addPayloads((200..<n).map { binaryInput($0, now: now) })
        try await store.publishResidentIndex()

        // Every item findable after the single publish; self-match exact.
        for i in stride(from: 0, to: n, by: 37) {
            let m = try await store.findNearest(probe: engram(i), modelID: "minilm", limit: 1)
            #expect(m.first?.itemID == "chunk-\(i)")
            #expect(m.first?.distance == 0)
        }
    }

    // ── (c) Crash-safety: kill mid-batch (drop before flush), reopen ─────────

    /// Single-add write-behind path, process killed before flush: the sidecar
    /// is stale/absent but the `vectors` table holds every row. A NEW
    /// VectorStore over the same files must rebuild from the table on first
    /// use, recover the exact count, and findNearest must still work.
    // slow: recovery asserts the chunk-123 probe; ~1.1 s alone (serial runs, 2026-11-05, debug build).
    @Test func crashBeforeFlushRecoversFromTable() async throws {
        let dbURL = sqliteURL()
        let sideURL = sidecarURL()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = 200

        // Session 1: write rows via the deferred single-add path, then DROP
        // the store WITHOUT flushing (simulates a crash mid-batch).
        do {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
            try await storage.open(schema: VectorStore.schemaDeclaration)
            let store = VectorStore(storage: storage, sidecarURL: sideURL)
            for i in 0..<n {
                try await store.addVector(itemID: "chunk-\(i)", engram: engram(i),
                                          modelID: "minilm", modelVersion: "1.0.0", filedAt: now)
            }
            // NO flush — the sidecar on disk is stale (absent or short).
        }

        // Session 2: reopen. The table is the durable source; the resident
        // index must rebuild from it because the sidecar live-count
        // disagrees with the table row count.
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let reopened = VectorStore(storage: storage, sidecarURL: sideURL)

        // Force the lazy build, then assert recovery.
        let m = try await reopened.findNearest(probe: engram(123), modelID: "minilm", limit: 1)
        #expect(m.first?.itemID == "chunk-123")
        #expect(m.first?.distance == 0)
        let rebuilds = await reopened.sidecarRebuildCount
        #expect(rebuilds >= 1, "stale sidecar must trigger a table rebuild; got \(rebuilds)")

        // Every row recovered: count distinct findable items.
        var found = 0
        for i in 0..<n {
            let r = try await reopened.findNearest(probe: engram(i), modelID: "minilm", limit: 1)
            if r.first?.itemID == "chunk-\(i)" && r.first?.distance == 0 { found += 1 }
        }
        #expect(found == n, "recovered \(found)/\(n) rows from the table")
    }
}
