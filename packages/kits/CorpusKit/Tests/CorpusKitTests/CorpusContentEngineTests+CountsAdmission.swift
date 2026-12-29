// CorpusContentEngineTests: counts admission tests. The suite and its traits are declared in CorpusContentEngineTests.swift.
// Past 150 lines: the four counts-admission cases (RI delta, pending-reference retrain, direct revisions, checkpoint rollback), each with its own engine setup.

import CorpusKitTestSupport
import CorpusKitProviders
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SynapseKit
import Testing
@testable import CorpusKit

extension CorpusContentEngineTests {
    /// SPEC B-22 guard 4; twin: g5a_ri_counts_path_delta_not_fold_safe.
    @Test func g5aRICountsPathDeltaNotFoldSafe() async throws {
        let storage = try makeScratchStorage()
        let records = ["first record", "second record", "pending record"].enumerated().map { index, text in
            CorpusContentRecord(id: "doc-\(index)", revision: 1,
                                digest: CorpusContentDigest.digest(text), text: text, filedAt: now)
        }
        let source = StaticContentSource(records: records)
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.trainTrainableSlots(now: now, boundedIDs: ["doc-0", "doc-1"])
        let counts = CorpusProviderCountsStore(storage: storage)
        try await counts.upsertReference(PersistedCountsReference(
            modelID: "random-indexing-v1", modelVersion: "1.1.0", contentID: "doc-2",
            revision: 1, digest: records[2].digest, updatedAt: now), into: storage.rowStore)
        try #require(try await counts.references(modelID: "random-indexing-v1", modelVersion: "1.1.0")
            .filter { !$0.isSubsumed }.count == 1)

        try await engine.trainTrainableSlots(now: now, force: true)
        #expect(await engine._trainingPathDecision(for: "random-indexing-v1") == .corpus(.deltaNotFoldSafe))
    }

    /// SPEC B-22 guard 6 and B-14; twin: rust/tests/content_engine_tests/training_unresolved.rs unresolved_pending_reference_retrains_from_surviving_content.
    @Test func unresolvedPendingReferenceRetrainsFromSurvivingContent() async throws {
        let storage = try makeScratchStorage()
        let anchor = CorpusContentRecord(id: "anchor", revision: 1,
            digest: CorpusContentDigest.digest("surviving anchor"), text: "surviving anchor", filedAt: now)
        let source = MissingPendingSource(anchor: anchor)
        let config = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(storage: storage, configuration: config, source: source,
            models: [.randomIndexing(provider: FoldSafeTestProvider())])
        try await engine.trainTrainableSlots(now: now, boundedIDs: [anchor.id])
        let counts = CorpusProviderCountsStore(storage: storage)
        try await counts.upsertReference(.init(modelID: "random-indexing-v1", modelVersion: "1.1.0",
            contentID: "missing", revision: 1, digest: "missing-digest", updatedAt: now), into: storage.rowStore)
        try #require(try await counts.references(modelID: "random-indexing-v1", modelVersion: "1.1.0")
            .contains { $0.contentID == "missing" && !$0.isSubsumed })
        let published = try await engine.trainTrainableSlots(now: now, force: true)
        #expect(await engine._trainingPathDecision(for: "random-indexing-v1") == .corpus(.pendingUnresolvable))
        #expect(published["random-indexing-v1"] != nil)
        let references = try await counts.references(modelID: "random-indexing-v1", modelVersion: "1.1.0")
        #expect(references.count == 2)
        let anchors = references.filter { $0.contentID == "anchor" }
        #expect(anchors.count == 1)
        let anchorReference = try #require(anchors.first)
        #expect(anchorReference.isSubsumed)
        #expect(anchorReference.revision == anchor.revision)
        #expect(anchorReference.digest == anchor.digest)
        let sentinels = references.filter { $0.contentID == "missing" }
        #expect(sentinels.count == 1)
        let sentinel = try #require(sentinels.first)
        #expect(sentinel.revision == 0)
        #expect(sentinel.digest == "")
        #expect(!sentinel.isSubsumed)
        let basis = try #require(try await BasisStore(storage: storage).load(modelID: "random-indexing-v1", modelVersion: "1.1.0"))
        #expect(basis.trainedChunkCount == 1)
        let expected = RandomIndexingProvider()
        expected.trainOnCorpus(texts: ["surviving anchor"])
        #expect(basis.basis == expected.serializeBasis())
    }

    /// SPEC B-14; twin: direct_revisions_use_the_same_restart_stable_counts_admission.
    @Test func directRevisionsUseTheSameRestartStableCountsAdmission() async throws {
        let (engine, source, storage, configuration) = try await attachedRI()
        let initialCount = await engine.maintainedDocumentCount()
        let initialVocab = await engine.maintainedVocabAnchor()
        let first = try await source.put("direct firstnovel", id: "direct", now: now.addingTimeInterval(1))
        try await engine.applyChange(.upsert(id: first.id, revision: first.revision, digest: first.digest),
                                     cursor: "1", now: now.addingTimeInterval(1))
        let firstVocab = await engine.maintainedVocabAnchor()
        #expect(await engine.maintainedDocumentCount() == initialCount + 1)
        #expect(firstVocab >= initialVocab)
        let second = try await source.put("direct firstnovel secondnovel", id: "direct", now: now.addingTimeInterval(2))
        try await engine.applyChange(.upsert(id: second.id, revision: second.revision, digest: second.digest),
                                     cursor: "2", now: now.addingTimeInterval(2))
        let secondVocab = await engine.maintainedVocabAnchor()
        #expect(secondVocab > firstVocab)
        #expect(await engine.maintainedDocumentCount() == initialCount + 1)
        let reopened = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopened.maintainedVocabAnchor() == secondVocab)
        #expect(await reopened.maintainedDocumentCount() == initialCount + 1)
        let third = try await source.put("direct firstnovel secondnovel thirdnovel", id: "direct", now: now.addingTimeInterval(3))
        try await reopened.applyChange(.upsert(id: third.id, revision: third.revision, digest: third.digest),
                                       cursor: "3", now: now.addingTimeInterval(3))
        let thirdVocab = await reopened.maintainedVocabAnchor()
        #expect(thirdVocab > secondVocab)
        let reopenedAgain = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopenedAgain.maintainedVocabAnchor() == thirdVocab)
        #expect(await reopenedAgain.maintainedDocumentCount() == initialCount + 1)
    }

    /// SPEC B-14; twin: direct_checkpoint_failure_rolls_back_counts_admission.
    @Test func directCheckpointFailureRollsBackCountsAdmission() async throws {
        let (engine, source, storage, _) = try await attachedRI()
        let counts = CorpusProviderCountsStore(storage: storage)
        let before = try #require(try await counts.load(modelID: "random-indexing-v1", modelVersion: "1.1.0"))
        let referencesBefore = try await counts.references(modelID: "random-indexing-v1", modelVersion: "1.1.0")
        let revision = try await source.put("direct atomic novel vocabulary", id: "direct-atomic", now: now.addingTimeInterval(1))
        guard case let .sqlite(url, _) = storage.configuration.backend else {
            Issue.record("Expected scratch SQLite storage")
            return
        }
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        try #require(opened == SQLITE_OK)
        let handle = try #require(db)
        try #require(sqlite3_exec(handle, "CREATE TRIGGER fail_direct_checkpoint BEFORE INSERT ON corpus_index_state BEGIN SELECT RAISE(ABORT, 'injected direct checkpoint failure'); END;", nil, nil, nil) == SQLITE_OK)
        let change = CorpusContentChange.upsert(id: revision.id, revision: revision.revision, digest: revision.digest)
        await #expect(throws: (any Error).self) {
            try await engine.applyChange(change, cursor: "direct-atomic-1", now: now.addingTimeInterval(1))
        }
        let afterFailure = try #require(try await counts.load(modelID: "random-indexing-v1", modelVersion: "1.1.0"))
        #expect(afterFailure.counts == before.counts)
        #expect(afterFailure.documentCount == before.documentCount)
        #expect(afterFailure.vocabSize == before.vocabSize)
        #expect(await engine.maintainedDocumentCount() == before.documentCount)
        #expect(await engine.maintainedVocabAnchor() == before.vocabSize)
        #expect(try await counts.references(modelID: "random-indexing-v1", modelVersion: "1.1.0") == referencesBefore)
        let states = CorpusIndexStateStore(storage: storage)
        #expect(try await states.state(for: revision.id) == nil)
        try #require(sqlite3_exec(handle, "DROP TRIGGER fail_direct_checkpoint;", nil, nil, nil) == SQLITE_OK)
        try await engine.applyChange(change, cursor: "direct-atomic-1", now: now.addingTimeInterval(1))
        let afterRetry = try #require(try await counts.load(modelID: "random-indexing-v1", modelVersion: "1.1.0"))
        #expect(afterRetry.documentCount == before.documentCount + 1)
        #expect(try await counts.references(modelID: "random-indexing-v1", modelVersion: "1.1.0")
            .filter { !$0.isSubsumed && $0.contentID == revision.id }.count == 1)
        #expect(try await states.state(for: revision.id)?.digest == revision.digest)
    }
}
