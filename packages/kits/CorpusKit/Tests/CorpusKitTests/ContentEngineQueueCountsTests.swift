import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

@Suite(.serialized, .scratchDirectory)
struct ContentEngineQueueCountsTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let modelID = "random-indexing-v1"
    private let modelVersion = "1.1.0"

    private func fixture() async throws
        -> (CorpusContentEngine, CorpusDocumentStore, SQLiteStorage, CorpusContentConfiguration)
    {
        let storage = try makeScratchStorage()
        try await migrateStandaloneProfile(storage)
        let source = CorpusDocumentStore(storage: storage)
        try await source.put("training anchor vocabulary", id: "anchor", now: now)
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.trainTrainableSlots(now: now)
        return (engine, source, storage, configuration)
    }

    /// SPEC C-14, B-14; Rust twin duplicate_reference_batch_commits_counts_and_checkpoint_once.
    @Test func duplicateReferenceBatchCommitsCountsAndCheckpointOnce() async throws {
        let (engine, source, storage, configuration) = try await fixture()
        let record = try await source.put("new unique queue vocabulary", id: "queued", now: now.addingTimeInterval(1))
        let change = CorpusContentChange.upsert(id: record.id, revision: record.revision, digest: record.digest)
        try await engine.enqueueChangeBatch([
            (change, "duplicate-cursor", now.addingTimeInterval(1)),
            (change, "duplicate-cursor", now.addingTimeInterval(2))
        ])
        try await engine.awaitIngestDrain()
        let counts = CorpusProviderCountsStore(storage: storage)
        #expect(try await counts.load(modelID: modelID, modelVersion: modelVersion)?.documentCount == 2)
        #expect(try await counts.references(modelID: modelID, modelVersion: modelVersion).filter { !$0.isSubsumed }.count == 1)
        #expect(await engine.maintainedDocumentCount() == 2)
        let anchor = await engine.maintainedVocabAnchor()
        await engine.dropIngestQueue()
        let reopened = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopened.maintainedDocumentCount() == 2)
        #expect(await reopened.maintainedVocabAnchor() == anchor)
        #expect(try await reopened.appliedFeedCursor() == "duplicate-cursor")
    }

    /// SPEC C-14; Rust twin queue_remove_readd_does_not_double_fold_counts_reference.
    @Test func queueRemoveReaddDoesNotDoubleFoldCountsReference() async throws {
        let (engine, source, storage, _) = try await fixture()
        let first = try await source.put("identity delta", id: "readd", now: now.addingTimeInterval(1))
        try await engine.enqueueChange(.upsert(id: first.id, revision: first.revision, digest: first.digest),
                                       cursor: "readd-1", writeInstant: now.addingTimeInterval(1))
        try await engine.awaitIngestDrain()
        #expect(await engine.maintainedDocumentCount() == 2)
        try await source.remove(id: first.id, now: now.addingTimeInterval(2))
        try await engine.enqueueChange(.remove(id: first.id, revision: first.revision),
                                       cursor: "readd-2", writeInstant: now.addingTimeInterval(2))
        try await engine.awaitIngestDrain()
        let second = try await source.put("identity delta", id: "readd", now: now.addingTimeInterval(3))
        try await engine.enqueueChange(.upsert(id: second.id, revision: second.revision, digest: second.digest),
                                       cursor: "readd-3", writeInstant: now.addingTimeInterval(3))
        try await engine.awaitIngestDrain()
        #expect(await engine.maintainedDocumentCount() == 2)
        let counts = CorpusProviderCountsStore(storage: storage)
        #expect(try await counts.references(modelID: modelID, modelVersion: modelVersion).filter { !$0.isSubsumed }.count == 1)
        await engine.dropIngestQueue()
    }

    /// SPEC C-14; Rust twin queue_revisions_advance_restart_stable_governor_anchors.
    @Test func queueRevisionsAdvanceRestartStableGovernorAnchors() async throws {
        let (engine, source, storage, configuration) = try await fixture()
        let counts = CorpusProviderCountsStore(storage: storage)
        let base = try #require(try await counts.load(modelID: modelID, modelVersion: modelVersion))
        let first = try await source.put("identity firstnovel", id: "revision", now: now.addingTimeInterval(1))
        try await engine.enqueueChange(.upsert(id: first.id, revision: first.revision, digest: first.digest),
                                       cursor: "revision-1", writeInstant: now.addingTimeInterval(1))
        try await engine.awaitIngestDrain()
        let firstAnchor = await engine.maintainedVocabAnchor()
        #expect(firstAnchor > base.vocabSize)
        #expect(await engine.maintainedDocumentCount() == 2)
        let second = try await source.put("identity firstnovel secondnovel", id: "revision", now: now.addingTimeInterval(2))
        try await engine.enqueueChange(.upsert(id: second.id, revision: second.revision, digest: second.digest),
                                       cursor: "revision-2", writeInstant: now.addingTimeInterval(2))
        try await engine.awaitIngestDrain()
        let secondAnchor = await engine.maintainedVocabAnchor()
        #expect(secondAnchor > firstAnchor)
        #expect(await engine.maintainedDocumentCount() == 2)
        let afterSecond = try #require(try await counts.load(modelID: modelID, modelVersion: modelVersion))
        #expect(afterSecond.counts == base.counts)
        #expect(afterSecond.vocabSize == secondAnchor)
        await engine.dropIngestQueue()
        let reopened = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopened.maintainedVocabAnchor() == secondAnchor)
        let third = try await source.put("identity firstnovel secondnovel thirdnovel", id: "revision", now: now.addingTimeInterval(3))
        try await reopened.enqueueChange(.upsert(id: third.id, revision: third.revision, digest: third.digest),
                                         cursor: "revision-3", writeInstant: now.addingTimeInterval(3))
        try await reopened.awaitIngestDrain()
        let thirdAnchor = await reopened.maintainedVocabAnchor()
        #expect(thirdAnchor > secondAnchor)
        #expect(await reopened.maintainedDocumentCount() == 2)
        await reopened.dropIngestQueue()
        let reopenedAgain = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopenedAgain.maintainedVocabAnchor() == thirdAnchor)
        #expect(await reopenedAgain.maintainedDocumentCount() == 2)
    }

    /// SPEC B-14; Rust twin failed_last_write_does_not_double_fold_counts_on_retry.
    @Test func failedLastWriteDoesNotDoubleFoldCountsOnRetry() async throws {
        let (engine, source, storage, configuration) = try await fixture()
        let record = try await source.put("retry must fold this document once", id: "retry", now: now.addingTimeInterval(1))
        let job = ContentIndexJob(change: .upsert(id: record.id, revision: record.revision, digest: record.digest),
                                  cursor: "retry-cursor")
        let prepared = try await engine.prepareQueueJob(job, now: now.addingTimeInterval(1), contentAlreadyPrepared: false)
        let update = try #require(prepared.countsUpdate)
        guard case let .sqlite(url, _) = storage.configuration.backend else {
            Issue.record("Expected scratch SQLite storage")
            return
        }
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        try #require(opened == SQLITE_OK)
        let handle = try #require(db)
        try #require(sqlite3_exec(handle, "CREATE TRIGGER fail_queue_checkpoint BEFORE INSERT ON corpus_index_state BEGIN SELECT RAISE(ABORT, 'injected queue checkpoint failure'); END;", nil, nil, nil) == SQLITE_OK)
        await #expect(throws: (any Error).self) {
            try await engine.commitQueueBatch(checkpoints: prepared.checkpoints, countsUpdates: [update], now: now.addingTimeInterval(1))
        }
        try #require(sqlite3_exec(handle, "DROP TRIGGER fail_queue_checkpoint;", nil, nil, nil) == SQLITE_OK)
        let retry = try await engine.prepareQueueJob(job, now: now.addingTimeInterval(2), contentAlreadyPrepared: false)
        try await engine.commitQueueBatch(checkpoints: retry.checkpoints, countsUpdates: [try #require(retry.countsUpdate)], now: now.addingTimeInterval(2))
        let counts = CorpusProviderCountsStore(storage: storage)
        #expect(try await counts.load(modelID: modelID, modelVersion: modelVersion)?.documentCount == 2)
        #expect(try await counts.references(modelID: modelID, modelVersion: modelVersion).filter { !$0.isSubsumed }.count == 1)
        #expect(await engine.maintainedDocumentCount() == 2)
        let reopened = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopened.maintainedDocumentCount() == 2)
        try await reopened.trainTrainableSlots(now: now.addingTimeInterval(3), force: true)
        #expect(try await counts.references(modelID: modelID, modelVersion: modelVersion).allSatisfy { $0.isSubsumed })
        #expect(try await counts.load(modelID: modelID, modelVersion: modelVersion)?.documentCount == 2)
        #expect(await reopened.maintainedDocumentCount() == 2)
    }
}
