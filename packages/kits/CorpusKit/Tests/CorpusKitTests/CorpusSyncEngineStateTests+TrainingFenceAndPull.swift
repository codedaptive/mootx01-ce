// Past 150 lines: the covered-key fence on each engine path (training, the initialised engine, CloudKit schema initialisation, composition pull), five tests of one fence.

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
    // MARK: S-251 training never embeds a covered chunk

    /// Through `Corpus(storage:models:)` and `reindex(now:)`, the trace records
    /// the spies' own calls, so no private seam is read. Before the erasure, the held S chunk is in the trained input (precondition). After
    /// the inbound erasure and a later live S chunk, the public reindex trains and embeds exactly
    /// the live texts for BOTH slots: T and the later S. No original S text and no scrubbed
    /// (empty) text appears in any training or embedding call.
    @Test func s251TrainNeverEmbedsACoveredChunk() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory
                .appendingPathComponent("corpus-train-covered-\(UUID().uuidString).sqlite3")
            let base = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            let trace = TrainingTrace()
            let receiver = try await twoSlotCorpus(base, trace: trace)
            try await receiver.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.ingest(textT, sourceID: sourceT, now: tIngest)

            trace.reset()
            try await receiver.reindex(now: tReingest)
            let trainedBefore = trainedTexts(trace.calls, model: "trace-ri-v1")
            try #require(trainedBefore.contains(textS), "precondition: the held S chunk is trained on before the erasure")

            let sender = try await makeDevice("train-sender")
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasures = try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName)
            let seam = CorpusKitSync.inboundStorage(wrapping: base)
            for row in erasures {
                _ = try await seam.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }
            try await receiver.ingest(textSReingested, sourceID: sourceS, now: tReingestLater)

            trace.reset()
            try await receiver.reindex(now: tReingestLater)
            let calls = trace.calls
            let live: Set<String> = [textT, textSReingested]
            for model in ["trace-ri-v1", "trace-lsa-v1"] {
                let trained = trainedTexts(calls, model: model)
                #expect(trained == live, "\(model) trained on \(trained.count) texts, expected exactly the live set")
                #expect(!trained.contains(textS), "\(model) trained on the erased S text")
                #expect(!trained.contains(""), "\(model) trained on a scrubbed empty text")
                let embedded = embeddedTexts(calls, model: model)
                #expect(embedded == live, "\(model) embedded \(embedded.count) texts, expected exactly the live set")
                #expect(!embedded.contains(textS), "\(model) embedded the erased S text")
                #expect(!embedded.contains(""), "\(model) embedded a scrubbed empty text")
            }
        }
    }

    // MARK: S-256 initialised engine fence: covered, unaffected and re-add keys

    /// A public Federation enable and disable, then an expunge of S. The outbound
    /// fence holds exactly the covered S keys; the unaffected T keys are not fenced; the re-add of
    /// S under its new identity is not fenced. A newer erasure is not written here: a local expunge
    /// covers every held S chunk, so no uncovered local row can be made.
    /// No Rust twin by name: covered by `s256_expunge_fences_the_covered_chunk_keys` and `guard_unaffected_source_keys_stay_unfenced` (corpus_erasure_phase_b_tests/expunge_fence.rs) and `s256_re_add_takes_a_new_key_that_is_not_fenced` (corpus_erasure_phase_b_tests/transport_repeated_erasure.rs).
    @Test func initializedEngineFenceExactCoveredUnaffectedAndNewReAddKeys() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("fence-keys")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let covered = try await chunkIDs(device.storage, source: sourceS)
            let unaffected = try await chunkIDs(device.storage, source: sourceT)
            let engine = FederationSyncEngine()
            try await CorpusKitSync.enable(engine: engine, kind: .federation,
                                           manifest: CorpusKitSync.manifest(zoneIdentifier: "fence-keys"),
                                           storage: device.storage)
            try await engine.disable()

            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let fencedAfterExpunge = try await fencedChunkIDs(device.storage, fenceTable: FederationSyncEngine.outboundFenceTable)
            #expect(covered.isSubset(of: fencedAfterExpunge), "a covered S key is not fenced")
            #expect(unaffected.isDisjoint(with: fencedAfterExpunge), "an unaffected T key is fenced")

            try await device.corpus.ingest(textSReingested, sourceID: sourceS, now: tReingest)
            let reAdded = try await chunkIDs(device.storage, source: sourceS).subtracting(covered)
            #expect(!reAdded.isEmpty, "the re-add wrote no new S key")
            let fencedAfterReAdd = try await fencedChunkIDs(device.storage, fenceTable: FederationSyncEngine.outboundFenceTable)
            #expect(reAdded.isDisjoint(with: fencedAfterReAdd), "the re-add under its new identity is fenced")
        }
    }

    // MARK: CloudKit schema initialisation (a schema gate, not a CloudKit engine proof)

    /// The CloudKit schema is initialised by the normal composition enable of kind
    /// `.cloudKit`: the adapter's enable calls the public `CKSideSchema.ensure(storage:)`, the
    /// registration records `.initialized` for `.cloudKit`, and a disable keeps it. On that
    /// registered instance, expunge fences the covered S keys in the generic outbound fence. This
    /// is a schema gate only: it is NOT a CloudKit engine or transport proof, which still awaits
    /// public CloudKit test support.
    /// No Rust twin: the Rust port has no CloudKit engine kind.
    @Test func cloudKitSchemaInitializationRecordsTheKindAndFencesCoveredKeys() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("cloudkit-schema")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let covered = try await chunkIDs(device.storage, source: sourceS)
            let adapter = CloudKitSchemaAdapter()
            try await CorpusKitSync.enable(engine: adapter, kind: .cloudKit,
                                           manifest: CorpusKitSync.manifest(zoneIdentifier: "cloudkit-schema"),
                                           storage: device.storage)
            try await adapter.disable()

            let outboxExists = try await device.storage.tableExists(CKSideSchema.outboxTable)
            #expect(outboxExists, "the CloudKit schema was not initialised by the normal enable")
            let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
            let recorded = try await store.state(for: .cloudKit)
            #expect(recorded == .initialized, "the cloudKit kind was not recorded as initialised: \(String(describing: recorded))")

            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let fenced = try await fencedChunkIDs(device.storage, fenceTable: CKSideSchema.outboundFenceTable)
            #expect(covered.isSubset(of: fenced), "a covered S key is not in the CloudKit outbound fence")
        }
    }

    // MARK: Composition pull: engine pull, then reconcile (no `now`: the cleanup writes no timestamps)

    /// `CorpusKitSync.pull(engine:corpus:)` pulls the engine, then reconciles the
    /// derived erasure state, and returns the engine's receipt exactly. The fixture receipt is
    /// pushed 3, pulled 7, conflicts 1 at `tExpunge`; the engine is pulled once; and the covered
    /// S chunk is hidden from keyword recall afterwards while T stays live.
    @Test func compositionPullReturnsTheEngineReceiptAfterReconciliation() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("pull-receipt")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let sender = try await makeDevice("pull-sender")
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasures = try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName)
            let seam = CorpusKitSync.inboundStorage(wrapping: device.storage)
            for row in erasures {
                _ = try await seam.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }

            let engine = ReceiptEngine(receipt: SyncReceipt(pushed: 3, pulled: 7, conflicts: 1, timestamp: tExpunge))
            let receipt = try await CorpusKitSync.pull(engine: engine, corpus: device.corpus)
            #expect(receipt.pushed == 3 && receipt.pulled == 7 && receipt.conflicts == 1,
                    "the composition pull did not return the engine's receipt: \(receipt)")
            #expect(receipt.timestamp == tExpunge, "the composition pull changed the receipt's timestamp")
            #expect(engine.pullCount == 1, "the engine was pulled \(engine.pullCount) times, expected once")
            let ranked = try await device.corpus.bm25TopKBySource(query: "glaciers", limit: 20).map { $0.sourceID }
            #expect(!ranked.contains(sourceS), "the covered S chunk ranks after the composition pull")
            let live = try await device.corpus.bm25TopKBySource(query: "orchard", limit: 20).map { $0.sourceID }
            #expect(live.contains(sourceT), "T is not live after the composition pull")
        }
    }

    /// The composition pull pulls the engine first, then reconciles. An interrupted
    /// cleanup (a failed vector delete, on the same two-model corpus) propagates: the pull throws
    /// and returns no receipt, the engine was pulled exactly once, the covered S chunk stays hidden
    /// from keyword recall, and T stays live.
    @Test func compositionPullPropagatesInterruptedCleanupAndKeepsCoveredHitsHidden() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = TestScratch.directory
                .appendingPathComponent("corpus-pull-interrupted-\(UUID().uuidString).sqlite3")
            let base = try await runBlockingTestWork {
                try SQLiteStorage(configuration: EstateConfiguration(
                    estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            }
            let faulty = CorpusErasureFaultStorage(wrapping: base)
            let receiver = try await twoSlotCorpus(faulty, trace: TrainingTrace())
            try await receiver.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.ingest(textT, sourceID: sourceT, now: tIngest)
            let sender = try await makeDevice("pull-interrupted-sender")
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasures = try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName)
            let seam = CorpusKitSync.inboundStorage(wrapping: faulty)
            for row in erasures {
                _ = try await seam.rowStore.upsertSync(
                    table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
            }

            faulty.arm(table: "vectors")
            let engine = ReceiptEngine(receipt: SyncReceipt(pushed: 3, pulled: 7, conflicts: 1, timestamp: tExpunge))
            var returned: SyncReceipt?
            var thrown: (any Error)?
            do {
                returned = try await CorpusKitSync.pull(engine: engine, corpus: receiver)
            } catch {
                thrown = error
            }
            try #require(faulty.faultCount >= 1, "precondition: the composition pull never reached the vector delete")
            #expect(thrown != nil, "an interrupted cleanup did not propagate out of the composition pull")
            #expect(returned == nil, "the composition pull returned a receipt although its cleanup failed")
            #expect(engine.pullCount == 1, "the engine was pulled \(engine.pullCount) times, expected once")
            let ranked = try await receiver.bm25TopKBySource(query: "glaciers", limit: 20).map { $0.sourceID }
            #expect(!ranked.contains(sourceS), "a covered S chunk ranks after the interrupted composition pull")
            let live = try await receiver.bm25TopKBySource(query: "orchard", limit: 20).map { $0.sourceID }
            #expect(live.contains(sourceT), "T is not live after the interrupted composition pull")
        }
    }
}
