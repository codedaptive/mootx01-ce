// CorpusTests: ingest queue tests. The suite and its traits are declared in CorpusTests.swift.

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
    /// A file-backed (SQLite) estate persists the Corpus
    /// ingest queue to a per-estate SQLite file BESIDE the estate — not a plaintext
    /// maildir. The sibling filename is `<estate-stem>.queue.sqlite` so two estates
    /// in the same directory never share a queue. Proven by:
    ///   1. `<estate-stem>.queue.sqlite` appears as a regular FILE beside the estate db.
    ///   2. No `corpus_ingest_queue/` maildir is created (no FilesystemBackend path).
    ///   3. The enqueued document is searchable via the per-estate queue path.
    @Test func ingestQueueIsDurableForSQLiteEstate() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory
                .appendingPathComponent("corpuskit-queue-\(UUID().uuidString).sqlite3")
            // Derive the per-estate sibling path the same way EstateConfiguration does:
            // <dir>/<estate-stem>.queue.sqlite — guarantees cross-estate isolation.
            let stem = url.deletingPathExtension().lastPathComponent
            let queueSibling = url.deletingLastPathComponent()
                .appendingPathComponent("\(stem).queue.sqlite")
            let oldMaildir = url.deletingLastPathComponent()
                .appendingPathComponent("corpus_ingest_queue")
            defer {
                try? FileManager.default.removeItem(at: url)
                try? FileManager.default.removeItem(at: queueSibling)
                try? FileManager.default.removeItem(at: oldMaildir)
            }

            let cfg = EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0)
            )
            let storage = try SQLiteStorage(configuration: cfg)
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            let queue = try #require(await corpus.ingestQueue)
            let completions = try queueTerminalEvents(queue)
            try await corpus.enqueueIngest(
                "durable queue content survives restart",
                sourceID: "doc-queue",
                now: Self.fixedNow
            )
            try await awaitTerminalJobs(completions, stream: CorpusContentEngine.encodeStreamID)
            try await corpus.publishVectorIndex()

            // The per-estate queue file must exist as a regular file (not a directory).
            var isDir: ObjCBool = false
            #expect(FileManager.default.fileExists(atPath: queueSibling.path, isDirectory: &isDir))
            #expect(!isDir.boolValue)  // must be a file, not a directory

            // No plaintext maildir may exist.
            #expect(!FileManager.default.fileExists(atPath: oldMaildir.path))

            // The enqueued document is searchable via the shared queue path.
            let results = try await corpus.recall("durable queue", limit: 5, now: Self.fixedNow)
            #expect(!results.isEmpty)
        }
    }

    /// The encode drain claims only stream="encode" jobs and does not disturb
    /// jobs on other streams sharing the same queue.
    ///
    /// The mounted drain worker and a manual `drainIngestQueueOnce` both drain
    /// the encode stream, so which of them claims the encode job is a race;
    /// the property under test is that NEITHER claims a job on another
    /// stream, so the assertion is on the foreign job staying claimable after
    /// the encode stream has drained to empty.
    @Test func encodeDrainIsStreamScoped() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // Build an in-memory corpus (no file I/O needed; stream isolation is
            // queue-level, not backend-level).
            let corpus = try await Self.makeCorpus()
            try await corpus.mountIngestQueue()
            let queue = try #require(await corpus.ingestQueue)
            let completions = try queueTerminalEvents(queue)

            // A job on a stream the encode drain must never claim, sharing the
            // queue with the encode job below.
            let foreignStream = StreamID(rawValue: "signal")
            let foreign = try IngestJob(
                sourceID: "doc-foreign", text: "foreign stream content", capturedAt: Self.fixedNow)
                .toJob(streamID: foreignStream, submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            try await queue.send(foreign)

            // Enqueue on the encode stream via the public API.
            try await corpus.enqueueIngest(
                "stream scoped encode content",
                sourceID: "doc-scoped",
                now: Self.fixedNow
            )
            // Drain the encode stream to empty: the worker or this pass claims
            // the encode job, never the foreign one.
            _ = try await corpus.drainIngestQueueOnce()
            try await awaitTerminalJobs(completions, stream: CorpusContentEngine.encodeStreamID)
            try await corpus.publishVectorIndex()
            #expect(try await corpus.drainIngestQueueOnce() == 0)

            // The encode job was ingested and is searchable.
            let results = try await corpus.recall("stream scoped encode", limit: 5, now: Self.fixedNow)
            #expect(!results.isEmpty)

            // The foreign job is still pending on its own stream.
            let untouched = try await queue.drain(stream: foreignStream, limit: 100_000)
            #expect(untouched.count == 1)
            #expect(untouched.first?.job.id == foreign.id)

            await corpus.dropIngestQueue()
        }
    }
}
