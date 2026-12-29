import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

@Suite("Late-window refusal", .serialized, .scratchDirectory)
struct LateWindowRefusalTests {
    /// Every committed bundle window is keyword-searchable: a batch ingest commits
    /// each window's keyword postings in the same transaction as its bundle rows, so
    /// a refusal in a later window leaves the earlier windows whole. Starting at
    /// logical 65023 leaves exactly 512 stamps before exhaustion, so 513 one-chunk
    /// items are the smallest fixture that commits a full window then refuses. The
    /// Rust twin is `late_window_refusal_keeps_committed_windows_searchable`, with
    /// the same assertions.
    @Test func lateWindowRefusalKeepsCommittedWindowsSearchable() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try await runBlockingTestWork { try makeScratchStorage() }
            try await ChunkClockRefusalTests.seedTopRow(storage, source: "raw-top", logical: 65023)
            let corpus = try await Corpus(storage: storage)
            let now = Date(timeIntervalSince1970: 1)
            let items = (1...513).map { index in
                let text = index == 1 ? "firstwindowwitness" :
                    (index == 513 ? "lastwindowwitness" : "Window payload item \(index).")
                return (text: text, sourceID: "late-window-\(index)", now: now)
            }
            await #expect(throws: CorpusKitError.counterExhausted) {
                try await corpus.ingestBatch(items)
            }
            #expect(try await BundleStore(storage: storage).count() == 513, "raw seed plus the first 512-item window")
            #expect(try await ChunkClockRefusalTests.storedChunks(storage, source: "late-window-1") == 1)
            #expect(try await ChunkClockRefusalTests.storedChunks(storage, source: "late-window-513") == 0)
            let firstHits = try await corpus.bm25TopKBySource(query: "firstwindowwitness", limit: 10)
            let lastHits = try await corpus.bm25TopKBySource(query: "lastwindowwitness", limit: 10)
            #expect(firstHits.map(\.sourceID) == ["late-window-1"], "the committed window's item is keyword-found")
            #expect(lastHits.isEmpty, "the refused window's item is not keyword-found")
            #expect(try await storage.rowStore.count(table: "iix_doclens", where: nil) == 512,
                    "the committed window's keyword document rows are durable")
        }
    }

    /// The sharded import stamps every item before its first bundle window, so a
    /// refusal anywhere in the import writes no bundle row and merges no shard
    /// postings. The same 513-item fixture as above goes through the internal
    /// `ingestBatchImport`, which sends every `.sqlite` backend estate to the
    /// sharded body (no item-count threshold). A file planted under the estate's
    /// shard prefix is deleted only by the sharded body's stale-shard sweep, which
    /// proves the route. The Rust twin is
    /// `sharded_import_refusal_writes_no_bundles_or_postings`, with the same assertions.
    @Test func shardedImportRefusalWritesNoBundlesOrPostings() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let estateURL = try #require(storage.configuration.backend.sqliteURLForShards)
            let estateStem = estateURL.deletingPathExtension().lastPathComponent
            let probe = estateURL.deletingLastPathComponent()
                .appendingPathComponent("import-shard-\(estateStem)-sweep-probe.sqlite3")
            try Data("stale shard stand-in".utf8).write(to: probe)
            try await ChunkClockRefusalTests.seedTopRow(storage, source: "raw-top", logical: 65023)
            let corpus = try await Corpus(storage: storage)
            let now = Date(timeIntervalSince1970: 1)
            let items = (1...513).map { index in
                let text = index == 1 ? "firstimportwitness" :
                    (index == 513 ? "lastimportwitness" : "Import payload item \(index).")
                return (text: text, sourceID: "sharded-import-\(index)", now: now)
            }
            await #expect(throws: CorpusKitError.counterExhausted) {
                try await corpus.ingestBatchImport(items)
            }
            #expect(!FileManager.default.fileExists(atPath: probe.path),
                    "the import on a SQLite estate must take the sharded body, whose sweep deletes the probe")
            #expect(try await BundleStore(storage: storage).count() == 1, "only the raw seed row is stored")
            #expect(try await ChunkClockRefusalTests.storedChunks(storage, source: "sharded-import-1") == 0)
            #expect(try await ChunkClockRefusalTests.storedChunks(storage, source: "sharded-import-513") == 0)
            #expect(try await storage.rowStore.count(table: "iix_termfreqs", where: nil) == 0,
                    "no shard's keyword postings are merged")
            #expect(try await storage.rowStore.count(table: "iix_doclens", where: nil) == 0,
                    "no shard's keyword document rows are merged")
            #expect(try await corpus.bm25TopKBySource(query: "firstimportwitness", limit: 10).isEmpty)
            #expect(try await corpus.bm25TopKBySource(query: "lastimportwitness", limit: 10).isEmpty)
            let seedRows = try await storage.rowStore.query(
                table: "chunks",
                where: .eq(Column(table: "chunks", name: "source_id"), .text("raw-top")),
                orderBy: [], limit: nil, offset: nil)
            #expect(seedRows.count == 1)
            #expect(seedRows.first?["physical_time"] == .int(Int64.max), "the seed row is unchanged")
            #expect(seedRows.first?["logical_count"] == .int(65023), "the seed row is unchanged")
        }
    }
}
