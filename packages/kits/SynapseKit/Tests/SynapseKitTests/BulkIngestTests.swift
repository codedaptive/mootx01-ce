import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

/// Tests for the import/migration-scale bulk ingest path.
///
/// The acceptance contract: import-scale vector ingestion must be bounded in
/// both reachable modes — sidecar-less bulk import must avoid a per-row
/// full-index rebuild, and sidecar-backed import must avoid a per-row
/// whole-sidecar rewrite plus per-row index rebuild. The fix is the batch
/// `addPayloads(_:)` API (one sidecar write + one index build per batch) and
/// the write-behind single-add path (deferred sidecar flush).
@Suite("BulkIngest", .serialized, .scratchDirectory)
struct BulkIngestTests {
    // ── Per-row append writes N times, batch writes once ────

    /// At the ResidentArrayStore level, per-row eager
    /// `append` writes the sidecar once PER ROW (the O(N²) disease), whereas
    /// `appendBatch` writes it ONCE for the whole batch. This is the structural
    /// contrast the import-scale regression guards against.
    @Test func appendBatchWritesSidecarOnceVsPerRowAppend() async throws {
        let n = 64
        func bytes(_ i: Int) -> [UInt8] {
            VectorPayload(engram: engram(i)).bytes
        }
        func key(_ i: Int) -> VectorRecordKey {
            VectorRecordKey(itemID: "item-\(i)", vectorIndex: 0, modelID: "model-a", modelVersion: "1")
        }

        // Per-row path: each eager append writes the sidecar, so n appends make n sidecar writes.
        let eagerURL = sidecarURL()
        let eager = ResidentArrayStore(sidecarURL: eagerURL)
        for i in 0..<n { try await eager.append(key: key(i), bytes: bytes(i)) }
        let eagerWrites = await eager.sidecarWriteCount
        #expect(eagerWrites == n,
                "per-row eager append must write the sidecar once per row (old O(N²) shape); got \(eagerWrites)")

        // Batch path: one appendBatch call writes the sidecar exactly once.
        let batchURL = sidecarURL()
        let batched = ResidentArrayStore(sidecarURL: batchURL)
        let records = (0..<n).map { (key: key($0), bytes: bytes($0)) }
        try await batched.appendBatch(records: records)
        let batchWrites = await batched.sidecarWriteCount
        #expect(batchWrites == 1,
                "appendBatch must write the sidecar exactly once for the whole batch; got \(batchWrites)")

        #expect(await eager.snapshot().liveCount == UInt32(n))
        #expect(await batched.snapshot().liveCount == UInt32(n))
    }

    // ── (a) O(n²)-shape regression: sidecar writes are O(batches), not O(N) ──

    /// The span-encode duty's shape: many deferred windows over a sidecar-
    /// backed store, each a small batch with some replacements. Each window
    /// costs ONE sidecar write, and the array, its partition table and both
    /// indexes at the end equal one build from the same final records: the
    /// in-place append and the incremental partition and index maintenance
    /// change nothing but the cost.
    @Test func sidecarDeferredWindowsEqualOneBuild() async throws {
        let dbURL = sqliteURL()
        let sideURL = sidecarURL()
        let dbURL2 = sqliteURL()
        let sideURL2 = sidecarURL()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: sideURL)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // 6 windows of 40 records; from the third window on, the first
        // 10 records of each window replace records of the previous one.
        let windows = 6, size = 40
        var final: [Int: VectorPayloadInput] = [:]
        for w in 0..<windows {
            let base = w * size
            let ids = (base..<(base + size)).map { $0 } + (w >= 2 ? ((base - size)..<(base - size + 10)).map { $0 } : [])
            let batch = ids.map { binaryInput($0, now: now) }
            let before = await store.sidecarWriteCount
            try await store.beginDeferredIndex()
            try await store.addPayloads(Array(batch.prefix(size / 2)))
            try await store.addPayloads(Array(batch.suffix(from: size / 2)))
            try await store.publishResidentIndex()
            let after = await store.sidecarWriteCount
            #expect(after - before == 1, "window \(w): \(after - before) sidecar writes, expected 1")
            for input in batch { final[Int(input.itemID.split(separator: "-")[1])!] = input }
        }

        // The reference: one build from the final records.
        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dbURL2, busyTimeout: 5.0)))
        try await storage2.open(schema: VectorStore.schemaDeclaration)
        let reference = VectorStore(storage: storage2, sidecarURL: sideURL2)
        try await reference.addPayloads(final.keys.sorted().map { final[$0]! })

        // The run table equals a full rebuild over the array.
        let snap = await store.snapshotForTesting()
        #expect(snap.modelPartitions == ResidentVectorArray.buildPartitions(keys: snap.keys))
        #expect(snap.liveCount == UInt32(final.count))

        // Every probe finds the same nearest record with the same distance.
        for i in stride(from: 0, to: windows * size, by: 3) {
            let a = try await store.findNearest(probe: engram(i), modelID: "minilm", limit: 3)
            let b = try await reference.findNearest(probe: engram(i), modelID: "minilm", limit: 3)
            #expect(a.map { "\($0.itemID):\($0.distance)" } == b.map { "\($0.itemID):\($0.distance)" }, "probe \(i)")
        }
    }
}
