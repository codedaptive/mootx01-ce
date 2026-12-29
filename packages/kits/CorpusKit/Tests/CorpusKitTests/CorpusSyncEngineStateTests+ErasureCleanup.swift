// Past 150 lines: the expunge cleanup cases (S-256 fence rollback, S-251 interrupted cleanup and retry, newer chunks kept), three tests of one cleanup transaction.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    // MARK: S-256 fence rollback

    /// Expunge writes the outbound fence in the same transaction as the scrub and the erasure
    /// row. The outbound fence store fails (an armed read or write on `_ck_outbound_fence`), so
    /// expunge must throw, and every row it would have changed must be unchanged. The fault must
    /// fire first: an expunge that never reaches the fence store fails the precondition, so a
    /// silent success cannot pass.
    @Test func s256FenceFailureRollsBackTheExpungeTransaction() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory
                .appendingPathComponent("corpus-fence-rollback-\(UUID().uuidString).sqlite3")
            let base = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            let faulty = CorpusErasureFaultStorage(wrapping: base)
            let corpus = try await Corpus(storage: faulty)
            // The CloudKit schema is initialised by the normal composition enable, so the
            // outbound fence store exists and expunge has a real fence write to attempt.
            let adapter = CloudKitSchemaAdapter()
            try await CorpusKitSync.enable(engine: adapter, kind: .cloudKit,
                                           manifest: CorpusKitSync.manifest(zoneIdentifier: "fence-rollback"),
                                           storage: faulty)
            try await adapter.disable()
            try await corpus.ingest(textS, sourceID: sourceS, now: tIngest)

            let chunksBefore = try await chunkSnapshot(base, source: sourceS)
            let metadataBefore = try await tableSnapshot(base, table: "corpus_metadata")
            let erasuresBefore = try await tableSnapshot(base, table: CorpusErasureStore.tableName)
            let outboxBefore = try await tableSnapshot(base, table: CKSideSchema.outboxTable)
            let fenceBefore = try await tableSnapshot(base, table: CKSideSchema.outboundFenceTable)

            faulty.arm(table: CKSideSchema.outboundFenceTable)
            let failure = await thrownError {
                try await corpus.expunge(sourceID: sourceS, now: tExpunge)
            }
            faulty.disarm()
            try #require(faulty.faultCount >= 1, "precondition: expunge never reached the outbound fence store")
            #expect(failure != nil, "expunge succeeded although its fence store failed")

            let chunksAfter = try await chunkSnapshot(base, source: sourceS)
            #expect(chunksAfter == chunksBefore, "a failed expunge changed chunk text or content hash")
            let metadataAfter = try await tableSnapshot(base, table: "corpus_metadata")
            #expect(metadataAfter == metadataBefore, "a failed expunge changed the merkle root in corpus_metadata")
            let erasuresAfter = try await tableSnapshot(base, table: CorpusErasureStore.tableName)
            #expect(erasuresAfter == erasuresBefore, "a failed expunge wrote an erasure row")
            let outboxAfter = try await tableSnapshot(base, table: CKSideSchema.outboxTable)
            #expect(outboxAfter == outboxBefore, "a failed expunge changed the outbox")
            let fenceAfter = try await tableSnapshot(base, table: CKSideSchema.outboundFenceTable)
            #expect(fenceAfter == fenceBefore, "a failed expunge changed the fence")
        }
    }

    // MARK: S-251 interrupted cleanup, exact ids, reopen

    /// An inbound erasure of S whose derived-state cleanup is interrupted by a failed
    /// vector delete, with two held slots. While the cleanup is incomplete, covered S chunks stay
    /// hidden from keyword recall and the verb throws. The retry removes exactly the covered ids
    /// from the BM25 index and from both models' vectors in every generation, is idempotent, leaves T
    /// live, and a reopen repeats the same answer.
    @Test func s251InterruptedCleanupRemainsHiddenAndRetryRemovesExactIDsAcrossAllModels() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory
                .appendingPathComponent("corpus-interrupted-cleanup-\(UUID().uuidString).sqlite3")
            let base = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            let faulty = CorpusErasureFaultStorage(wrapping: base)
            let trace = TrainingTrace()
            let receiver = try await twoSlotCorpus(faulty, trace: trace)
            try await receiver.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.ingest(textT, sourceID: sourceT, now: tIngest)
            let coveredIDs = try await chunkIDs(base, source: sourceS)
            let liveIDs = try await chunkIDs(base, source: sourceT)
            let models = ["trace-ri-v1", "trace-lsa-v1"]

            let sender = try await makeDevice("interrupted-sender")
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasures = try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName)
            let seam = CorpusKitSync.inboundStorage(wrapping: faulty)
            for row in erasures {
                _ = try await seam.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }

            faulty.arm(table: "vectors")
            let interrupted = await thrownError { try await receiver.reconcileErasureDerivedState() }
            try #require(faulty.faultCount >= 1, "precondition: the cleanup never deleted a vector row")
            #expect(interrupted != nil, "an interrupted cleanup reported success")
            let hiddenWhileInterrupted = try await receiver.bm25TopKBySource(query: "glaciers", limit: 20)
                .map { $0.sourceID }
            #expect(!hiddenWhileInterrupted.contains(sourceS), "a covered S chunk ranks while the cleanup is incomplete")

            faulty.disarm()
            try await receiver.reconcileErasureDerivedState()
            try await receiver.reconcileErasureDerivedState()
            for model in models {
                #expect(try await heldRowCountEveryGeneration(base: base, ids: coveredIDs, model: model) == 0,
                        "a covered vector survived the retry in \(model)")
                for id in liveIDs {
                    let vector = try await receiver.sharedVectorStore.getVector(
                        itemID: id.uuidString, modelID: model)
                    #expect(vector != nil, "a live T vector was removed in \(model): \(id)")
                }
            }
            let rankedAfter = try await receiver.bm25TopKBySource(query: "glaciers", limit: 20).map { $0.sourceID }
            #expect(!rankedAfter.contains(sourceS), "a covered S chunk ranks after the retry")
            let liveRanked = try await receiver.bm25TopKBySource(query: "orchard", limit: 20).map { $0.sourceID }
            #expect(liveRanked.contains(sourceT), "T is not live after the retry")

            let reopened = try await twoSlotCorpus(base, trace: trace)
            try await reopened.reconcileErasureDerivedState()
            for model in models {
                #expect(try await heldRowCountEveryGeneration(base: base, ids: coveredIDs, model: model) == 0,
                        "a reopen restored a covered vector in \(model)")
            }
        }
    }

    /// SPEC § 13.8; twin: s251_interrupted_cleanup_remains_hidden_and_retry_removes_exact_ids_across_all_models.
    @Test func interruptedErasureCleanupPreservesNewerChunksOfSameSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory.appendingPathComponent("corpus-newer-cleanup-\(UUID().uuidString).sqlite3")
            let base = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            let faulty = CorpusErasureFaultStorage(wrapping: base)
            let trace = TrainingTrace()
            let receiver = try await twoSlotCorpus(faulty, trace: trace)
            try await receiver.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.ingest(textT, sourceID: sourceT, now: tIngest)
            let covered = try await chunkIDs(base, source: sourceS)
            try #require(!covered.isEmpty)
            let sender = try await makeDevice("newer-cleanup-sender")
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let seam = CorpusKitSync.inboundStorage(wrapping: faulty)
            for row in try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName) {
                _ = try await seam.rowStore.upsertSync(table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }
            try await receiver.ingest(textSReingested, sourceID: sourceS, now: tReingest)
            let newer = try await chunkIDs(base, source: sourceS).subtracting(covered)
            try #require(newer.count == 1)
            for model in ["trace-ri-v1", "trace-lsa-v1"] {
                for id in covered.union(newer) {
                    #expect(try await receiver.sharedVectorStore.getVector(itemID: id.uuidString, modelID: model) != nil)
                }
            }
            faulty.arm(table: "vectors")
            let interrupted = await thrownError { try await receiver.reconcileErasureDerivedState() }
            faulty.disarm()
            try #require(faulty.faultCount >= 1)
            #expect(interrupted != nil)
            let during = try await receiver.recall("lighthouse", limit: 20, now: tReingest).map(\.chunk.id)
            #expect(covered.isDisjoint(with: during))
            #expect(newer.isSubset(of: Set(during)))
            try await receiver.reconcileErasureDerivedState()
            let reopened = try await twoSlotCorpus(base, trace: trace)
            try await reopened.reconcileErasureDerivedState()
            for corpus in [receiver, reopened] {
                for model in ["trace-ri-v1", "trace-lsa-v1"] {
                    #expect(try await heldRowCountEveryGeneration(base: base, ids: covered, model: model) == 0)
                    for id in newer {
                        #expect(try await corpus.sharedVectorStore.getVector(itemID: id.uuidString, modelID: model) != nil)
                    }
                }
                let oldKeyword = try await corpus.bm25TopKBySource(query: "glaciers", limit: 20).map(\.sourceID)
                let newKeyword = try await corpus.bm25TopKBySource(query: "lighthouse", limit: 20).map(\.sourceID)
                #expect(!oldKeyword.contains(sourceS))
                #expect(newKeyword.contains(sourceS))
                let hits = try await corpus.recall("lighthouse", limit: 20, now: tReingest).map(\.chunk.id)
                #expect(covered.isDisjoint(with: hits))
                #expect(newer.isSubset(of: Set(hits)))
            }
        }
    }
}
