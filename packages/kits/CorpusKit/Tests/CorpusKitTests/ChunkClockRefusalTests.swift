// ChunkClockRefusalTests.swift
//
// Refusals at the top of the chunk clock (corpus-chunk-hlc-s187). A seed at
// (Int64.max, Int32.max) has no representable successor, so the next stamp throws
// CorpusKitError.counterExhausted before anything is written. The seam is a raw top
// row: a chunks row written through the storage row store with physical_time =
// Int64.max and logical_count = Int32.max. No other path in the estate reaches that
// state.
//
// A permanent refusal is never retried. The queued paths reply the job `.blocked`
// once and record the source as refused content. The content engine twin is driven
// by its ingest failure hook, which throws the refusal, because the content engine
// stamps no chunks.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing

@testable import CorpusKit

@Suite("Chunk clock refusal", .serialized, .scratchDirectory)
struct ChunkClockRefusalTests {

    /// G4: a Corpus opened on a top seed refuses its first ingest with a typed error,
    /// and no chunk is written for that ingest. The raw top row is the only chunk.
    @Test func seedAtTheTrueTopRefusesTheFirstIngest() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await Self.seedTopRow(storage, source: "top-seam")
            let corpus = try await Corpus(storage: storage)
            await #expect(throws: CorpusKitError.counterExhausted) {
                try await corpus.ingest("Refused at the top.", sourceID: "top-refused", now: Self.refusalNow)
            }
            #expect(try await BundleStore(storage: storage).count() == 1, "only the raw top row is stored")
            #expect(try await Self.storedChunks(storage, source: "top-refused") == 0)
        }
    }

    /// G5, serial path: a failure hook is armed, so each attempt is visible. The
    /// pass-through hook lets the real ingest run and refuse. One attempt, one blocked
    /// reply, and one refused record.
    @Test func queuedIngestRefusedAtTheTopIsRepliedBlockedOnce() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await Self.seedTopRow(storage, source: "top-seam")
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            let attempts = RefusalCallCounter()
            await corpus._armIngestFailureHook { _ in attempts.next() }
            try await corpus.enqueueIngest("Queued text the top row refuses.", sourceID: "queued-refused", now: Self.refusalNow)
            try await corpus.awaitIngestDrain(timeout: .seconds(20))
            #expect(attempts.count == 1, "a permanent refusal is not retried; attempts: \(attempts.count)")
            #expect(try await legacyTerminalStatuses(storage, stream: Corpus.encodeStreamID) == ["blocked"])
            #expect(try await corpus.drainIngestQueueOnce() == 0)
            #expect(attempts.count == 1, "a second drain must not retry the refusal")
            #expect(await corpus.ingestRefusedContent() == ["queued-refused": CorpusKitError.counterExhausted])
            #expect(try await Self.storedChunks(storage, source: "queued-refused") == 0)
            await corpus.dropIngestQueue()
        }
    }

    /// G5, batch fast path: source preparation is observed without arming the serial
    /// failure hook. The first source has a batch attempt plus one fallback; every
    /// other source has only its fallback. Every job's persisted reply is blocked.
    @Test func queuedBatchRefusedAtTheTopRepliesEachJobBlockedOnce() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await Self.seedTopRow(storage, source: "top-seam")
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            let attempts = RefusalCallCounter()
            await corpus.observeRefusalAttempts(attempts)
            try await corpus.enqueueIngestBatch([
                (text: "Batch alpha refused.", sourceID: "batch-a", now: Self.refusalNow),
                (text: "Batch beta refused.", sourceID: "batch-b", now: Self.refusalNow),
                (text: "Batch gamma refused.", sourceID: "batch-c", now: Self.refusalNow)
            ])
            try await corpus.awaitIngestDrain(timeout: .seconds(20))
            #expect(try await legacyTerminalStatuses(storage, stream: Corpus.encodeStreamID) == ["blocked", "blocked", "blocked"])
            #expect(try await corpus.drainIngestQueueOnce() == 0)
            #expect(attempts.countsBySource == ["batch-a": 2, "batch-b": 1, "batch-c": 1],
                    "batch attempt plus one fallback per job, with no permanent-refusal retries")
            #expect(await corpus.ingestRefusedContent() == [
                "batch-a": CorpusKitError.counterExhausted,
                "batch-b": CorpusKitError.counterExhausted,
                "batch-c": CorpusKitError.counterExhausted
            ])
            for source in ["batch-a", "batch-b", "batch-c"] {
                #expect(try await Self.storedChunks(storage, source: source) == 0, "\(source) must not ingest")
            }
            #expect(try await BundleStore(storage: storage).count() == 1, "only the raw top row is stored")
            await corpus.dropIngestQueue()
        }
    }

    /// G5, sharded import fast path: count at the single writer's preparation boundary,
    /// just as in Rust. The first source has a batch attempt plus one fallback; the
    /// second has one fallback. Both persisted replies must be blocked, not done.
    @Test func queuedImportRefusedAtTheTopRepliesEachJobBlockedOnce() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await Self.seedTopRow(storage, source: "top-seam")
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            let attempts = RefusalCallCounter()
            await corpus.observeRefusalAttempts(attempts)
            try await corpus.enqueueIngestBatchImport([
                (text: "Import alpha refused.", sourceID: "import-a", now: Self.refusalNow),
                (text: "Import beta refused.", sourceID: "import-b", now: Self.refusalNow)
            ])
            // The import worker drains in the background; wait on the stream, not on time.
            let importQueue = try #require(await corpus.importQueue)
            try await importQueue.awaitDrain(stream: Corpus.importStreamID, timeout: .seconds(20))
            #expect(try await legacyTerminalStatuses(storage, stream: Corpus.importStreamID) == ["blocked", "blocked"])
            #expect(try await corpus.drainImportQueueOnce() == 0)
            #expect(attempts.countsBySource == ["import-a": 2, "import-b": 1],
                    "import batch attempt plus one fallback per job, with no permanent-refusal retries")
            #expect(await corpus.ingestRefusedContent() == [
                "import-a": CorpusKitError.counterExhausted,
                "import-b": CorpusKitError.counterExhausted
            ])
            #expect(try await Self.storedChunks(storage, source: "import-a") == 0)
            #expect(try await Self.storedChunks(storage, source: "import-b") == 0)
            #expect(try await BundleStore(storage: storage).count() == 1, "only the raw top row is stored")
            await corpus.dropIngestQueue()
        }
    }

    /// A refused source leaves the refused record once a later ingest of that source
    /// succeeds. The refusal here comes from the hook, on an estate with no top seed,
    /// so the later ingest can succeed.
    @Test func refusedSourceLeavesTheRecordWhenALaterIngestSucceeds() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try await runBlockingTestWork { try makeScratchStorage() }
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            await corpus._armIngestFailureHook { _ in throw CorpusKitError.counterExhausted }
            try await corpus.enqueueIngest("Healing text, first attempt.", sourceID: "heal-doc", now: Self.refusalNow)
            try await corpus.awaitIngestDrain(timeout: .seconds(20))
            #expect(await corpus.ingestRefusedContent() == ["heal-doc": CorpusKitError.counterExhausted])

            await corpus._armIngestFailureHook(nil)
            try await corpus.enqueueIngest("Healing text, second attempt.", sourceID: "heal-doc", now: Self.refusalNow)
            try await corpus.awaitIngestDrain(timeout: .seconds(20))
            #expect(try await Self.storedChunks(storage, source: "heal-doc") > 0, "the later ingest lands")
            #expect(await corpus.ingestRefusedContent().isEmpty, "the record clears once a later ingest succeeds")
            await corpus.dropIngestQueue()
        }
    }

    /// Direct single, batch and both import bodies must heal queued refusals too,
    /// including successful empty-text no-ops, without clearing unrelated sources.
    @Test(arguments: RefusedSourceRecoveryPath.allCases, ["Recovered directly.", ""])
    func refusedSourceLeavesTheRecordWhenADirectIngestSucceeds(
        path: RefusedSourceRecoveryPath, text: String
    ) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // `ingestBatchImport` sends SQLite estates to the sharded body and every
            // other estate to the serial body, so the serial import case runs on an
            // InMemory estate. Its ingest queue is a transient in-RAM queue.
            let storage: any Storage = path == .serialImport
                ? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
                : try makeScratchStorage()
            if path == .serialImport {
                #expect(!(storage is SQLiteStorage), "the serial import case must take the serial body")
            }
            let corpus = try await Corpus(storage: storage)
            try await corpus.mountIngestQueue()
            await corpus._armIngestFailureHook { _ in throw CorpusKitError.counterExhausted }
            try await corpus.enqueueIngestBatch([
                (text: "First refused source.", sourceID: "heal-a", now: Self.refusalNow),
                (text: "Second refused source.", sourceID: "heal-b", now: Self.refusalNow),
                (text: "Unrelated refused source.", sourceID: "keep-refused", now: Self.refusalNow)
            ])
            try await corpus.awaitIngestDrain(timeout: .seconds(20))
            #expect(await corpus.ingestRefusedContent() == [
                "heal-a": CorpusKitError.counterExhausted,
                "heal-b": CorpusKitError.counterExhausted,
                "keep-refused": CorpusKitError.counterExhausted
            ])
            // Stop both workers so only the direct call can clear the records.
            await corpus.dropIngestQueue()
            await corpus._armIngestFailureHook(nil)

            let items = ["heal-a", "heal-b"].map { (text: text, sourceID: $0, now: Self.refusalNow) }
            switch path {
            case .single:
                for item in items {
                    try await corpus.ingest(item.text, sourceID: item.sourceID, now: item.now)
                }
            case .batch:
                try await corpus.ingestBatch(items)
            case .serialImport, .shardedImport:
                try await corpus.ingestBatchImport(items)
            }

            for item in items {
                #expect(try await Self.storedChunks(storage, source: item.sourceID) == (text.isEmpty ? 0 : 1))
            }
            #expect(await corpus.ingestRefusedContent() == ["keep-refused": CorpusKitError.counterExhausted],
                    "only the successfully re-ingested sources leave the refusal record")
        }
    }

}
