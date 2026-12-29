// CorpusTests: restart rebuild tests. The suite and its traits are declared in CorpusTests.swift.

import CorpusKitTestSupport
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension CorpusTests {
    // MARK: - BM25 restart rebuild (durable via InvertedIndexStore)
    /// Keyword recall survives a process restart because InvertedIndexStore
    /// persists term frequencies to SQLite and loads them on open — no chunk
    /// body scan required. A second Corpus on the same storage opens the
    /// durable inverted index and immediately serves keyword hits from it.
    ///
    /// The regression this test guards: before InvertedIndexStore, Corpus.init
    /// rebuilt an in-memory BM25Index by scanning all chunk bodies. That path
    /// produced wrong results when `decodeChunk` dropped rows for primitive-
    /// form SQLite reads. Now the keyword state is a first-class persisted
    /// artefact: `keywordScore` is non-nil on results for text ingested in
    /// a prior session, proving the index survived the restart.
    @Test func bm25RestartRebuildRoundTrip() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            // First "session": ingest a document with distinctive keyword content.
            let first = try await Corpus(storage: storage)
            try await first.ingest(
                "Keyword recall must survive a process restart in CorpusKit.",
                sourceID: "doc-restart",
                now: Self.fixedNow
            )

            // Second "session": new Corpus on the same storage, simulating restart.
            // InvertedIndexStore.open() loads the persisted term-freq rows;
            // no allChunks() body scan occurs. Keyword recall is immediately live.
            let second = try await Corpus(storage: storage)
            let results = try await second.recall("keyword recall", limit: 5, now: Self.fixedNow)

            // Results must be non-empty and must carry a keyword score. The
            // non-nil keywordScore confirms the durable inverted index was
            // loaded successfully — not reconstructed from empty state.
            #expect(!results.isEmpty)
            #expect(results.contains { $0.keywordScore != nil })
        }
    }

    /// The SQLite-backed twin of `bm25RestartRebuildRoundTrip`. The InMemory
    /// backend keeps `.uuid`/`.hlc` TypedValues on read, but SQLite returns the
    /// primitive forms (`.text` id, `.int` hlc), so running the round trip on
    /// SQLite exercises `decodeChunk` on those values. It exercises
    /// InvertedIndexStore's on-disk persistence on the SQLite-backed path.
    @Test func bm25RestartRebuildRoundTripSQLite() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory
                .appendingPathComponent("corpuskit-reopen-\(UUID().uuidString).sqlite3")
            defer { try? FileManager.default.removeItem(at: url) }

            // First session: ingest over a real SQLite estate, then drop the
            // Corpus so nothing stays resident in memory.
            do {
                let storage = try SQLiteStorage(configuration: EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: url, busyTimeout: 5.0)
                ))
                let first = try await Corpus(storage: storage)
                try await first.ingest(
                    "Keyword recall must survive a process restart in CorpusKit.",
                    sourceID: "doc-restart-sqlite",
                    now: Self.fixedNow
                )
            }

            // Second session: a brand-new Corpus over the SAME on-disk estate,
            // simulating a process restart. Keyword recall is served from the
            // durable InvertedIndexStore: open() loads the persisted term-freq and
            // doc-length rows into RAM — no allChunks() body scan — and the
            // chunkSourceMap is warm-loaded by BundleStore.chunkSourcePairs(), which
            // reads full chunk rows. Recall is live immediately from the on-disk index.
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0)
            ))
            let second = try await Corpus(storage: storage)
            let results = try await second.recall("keyword recall", limit: 5, now: Self.fixedNow)

            #expect(!results.isEmpty)
            #expect(results.contains { $0.keywordScore != nil })
        }
    }
}
