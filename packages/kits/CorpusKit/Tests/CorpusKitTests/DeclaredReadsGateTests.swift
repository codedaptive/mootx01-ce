// Gates for request s197-declared-reads (S-197, S-205 item 5): a CorpusKit reader
// touches a table only after that table's declaration is registered on the same
// Storage instance by `open`, `migrate` or `openExisting`.
//
// PersistenceKit push 2 makes an undeclared row operation refuse. These gates do not
// wait for it: `DeclaringOnlyStorage` forwards to a real SQLiteStorage and refuses any
// row operation on a table no declaration registered through the wrapper names, so an
// undeclared read fails here today.
//
// - C1 gate: the legacy import drain completes on a SQLite estate (integrate-only, S-220).
// - C2 pins: the frozen attached engine registers its declarations, and a frozen open
//   over a behind profile ledger is refused (green today).
// - C3 pin: the reindex latch propagates a failed queue count (green today).
// - C5 gates: WingLexiconStore opens its own payload declaration, and reports a
//   missing payload table as `WingLexiconError.unavailable` (red until C5 lands).

import CorpusKitTestSupport
import Foundation
import Testing
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import Synchronization

// MARK: - Suite

@Suite("DeclaredReadsGate", .serialized, .scratchDirectory)
struct DeclaredReadsGateTests {
    let now = Date(timeIntervalSince1970: 1_790_000_000)
    let wingID = "2f17c1ab-86b5-48a1-9d46-80e077660701"

    // MARK: C1

    /// C1 gate, Swift twin of Rust `import_drain_on_a_sqlite_estate_completes`. A bulk
    /// import through the legacy `Corpus.enqueueIngestBatchImport` on a SQLite estate
    /// drains on the import worker's own connection to `queue.sqlite`: each imported
    /// source has stored chunks, and every `queuekit_jobs` row on the import stream is
    /// terminal with a persisted `done` reply. The job rows are read on a fresh queue
    /// connection that opens QueueKit's schema first, so the read is of a declared table.
    ///
    /// Integrate-only (ruling S-220): green today, and it can only go red under
    /// PersistenceKit push 2, when an undeclared `queuekit_jobs` read on the import
    /// connection is refused. The table has only text, int and blob columns, so today an
    /// undeclared decode reads it exactly as a declared one does.
    @Test func importDrainOnASQLiteEstateCompletes() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try await runBlockingTestWork { try Self.sqliteInstance(Self.scratchURL("declared-reads-import")) }
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            let importQueue = try #require(await corpus.importQueue)
            let completions = try queueTerminalEvents(importQueue)
            let sources = ["import-alpha", "import-beta"]
            try await corpus.enqueueIngestBatchImport([
                (text: "Import alpha harbour ferry note.", sourceID: sources[0], now: now),
                (text: "Import beta copper lantern note.", sourceID: sources[1], now: now),
            ])
            // Each terminal notification follows its commit on the import worker's connection.
            try await awaitTerminalJobs(completions, count: sources.count, stream: Corpus.importStreamID)
            #expect(try await corpus.importQueueDepth() == (pending: 0, inFlight: 0))
            await corpus.dropIngestQueue()

            let bundle = BundleStore(storage: storage)
            for source in sources {
                #expect(try await !bundle.chunksForSource(source).isEmpty, "\(source) must be imported")
            }

            let queueStorage = try await runBlockingTestWork {
                try SQLiteStorage(configuration: storage.configuration.queueSibling(filename: "queue.sqlite"))
            }
            try await PersistenceKitBackend.openSchema(on: queueStorage)
            let rows = try await queueStorage.rowStore.query(
                table: "queuekit_jobs",
                where: .eq(Column(table: "queuekit_jobs", name: "stream_id"),
                           .text(Corpus.importStreamID.rawValue)),
                orderBy: [], limit: nil, offset: nil)
            #expect(rows.count == sources.count, "one job row per imported source")
            for row in rows {
                #expect(row["status"] == .text("done"), "no import job is left pending")
                #expect(row["signal_status"] == .text("done"), "each import job replied done")
            }
            await queueStorage.close()
            await storage.close()
        }
    }

}
