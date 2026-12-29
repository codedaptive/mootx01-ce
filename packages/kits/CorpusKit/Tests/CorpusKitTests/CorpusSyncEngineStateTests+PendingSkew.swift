// Past 150 lines: the pending-skew retirement with an erasure, two argument tables and the batch-boundary case on the setup in CorpusSyncEngineStateTests+PendingSkewFixtures.swift.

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
    // MARK: Pending-skew retirement with an erasure

    /// The matrix: a committed erasure of `sourceS` retires the held pending-skew
    /// entries of each covered canonical key in every stored version (HLC and schema), whatever
    /// the path: the local expunge, or a receive of the sender's erasure row through a direct
    /// insert, a direct upsert or a caller-owned transaction. It leaves the entries of another
    /// table with the same key, of an unrelated source, and of the re-add key. A receive covers
    /// only chunks at or before the erasure stamp, so its re-add is held before the erasure
    /// arrives; the local expunge covers every held chunk, so its re-add follows the expunge.
    /// The never-initialized cases assert that retirement creates no foreign side tables.
    /// Receives call the inbound seam directly, not a sync transport; CloudKit cases use the
    /// schema adapter, not a live CloudKit backend.
    @Test(arguments: PendingSkewPath.allCases, PendingSkewState.allCases)
    fileprivate func coveredPendingSkewRetiresWithErasure(path: PendingSkewPath, state: PendingSkewState) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("pending-\(path.rawValue)-\(state.rawValue)")
            let spy = FaultingStorage(wrapping: device.storage)
            let corpus = try await Corpus(storage: spy)
            try await initializeEngine(state, on: spy)
            try await corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let covered = try await chunkIDs(device.storage, source: sourceS)
            let unaffected = try await chunkIDs(device.storage, source: sourceT)
            try #require(!covered.isEmpty, "precondition: source S holds no chunk")
            let erasure = try await senderErasureRow()
            let seam = CorpusKitSync.inboundStorage(wrapping: spy)
            let pending = state.pendingTable

            if let pending {
                try await holdCoveredEntries(covered: covered, unaffected: unaffected, sideTable: pending, on: spy)
                let held = try await heldEntries(spy.rowStore, sideTable: pending, table: "chunks", rowKeys: covered)
                try #require(held.count == 3 * covered.count, "precondition: \(held.count) entries held for the covered keys")
                let storedSpellings = Set(held.compactMap { row -> String? in
                    guard case let .text(key)? = row["row_key"] else { return nil }
                    return key
                })
                #expect(storedSpellings == Set(covered.flatMap { [$0.uuidString, $0.uuidString.lowercased()] }),
                        "the covered entries do not store both spellings of each key")
            }

            var reAdd: Set<UUID> = []
            if path != .localExpunge {
                try await corpus.ingest(textSReingested, sourceID: sourceS, now: tReingest)
                reAdd = try await holdReAdd(on: spy, covered: covered, sideTable: pending)
            }
            let failure = await thrownError {
                try await applyErasure(path, corpus: corpus, seam: seam, erasure: erasure)
            }
            if path == .localExpunge {
                try await corpus.ingest(textSReingested, sourceID: sourceS, now: tReingest)
                reAdd = try await holdReAdd(on: spy, covered: covered, sideTable: pending)
            }
            try #require(reAdd.count == 1, "precondition: the re-add made \(reAdd.count) chunk keys, expected one")

            #expect(failure == nil, "the erasure failed: \(String(describing: failure))")
            let stamp = try await CorpusErasureStore(storage: device.storage).erasureStamp(sourceID: sourceS)
            #expect(stamp != nil, "the erasure was not stored")
            let texts = try await chunkTexts(device.storage, source: sourceS)
            for key in covered {
                #expect(texts[key] == "", "a covered chunk kept its text")
            }
            for key in reAdd {
                #expect(texts[key] == textSReingested, "the re-add chunk lost its text")
            }

            if let pending {
                let retired = try await heldEntries(
                    device.storage.rowStore, sideTable: pending, table: "chunks", rowKeys: covered)
                #expect(retired.isEmpty, "the erasure left \(retired.count) held entries of covered keys")
                let otherTable = try await heldEntries(
                    device.storage.rowStore, sideTable: pending, table: "other_items", rowKeys: covered)
                #expect(otherTable.count == covered.count, "an entry of another table with a covered key was dropped")
                let unrelated = try await heldEntries(
                    device.storage.rowStore, sideTable: pending, table: "chunks", rowKeys: unaffected)
                #expect(unrelated.count == unaffected.count, "an entry of an unrelated source was dropped")
                let readded = try await heldEntries(
                    device.storage.rowStore, sideTable: pending, table: "chunks", rowKeys: reAdd)
                #expect(readded.count == reAdd.count, "the held entry of the re-add key was dropped")
            }

            let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
            let foreignEngines: [(kind: CorpusSyncEngineKind, tables: [String])] = [
                (.federation, [FederationSyncEngine.pendingSkewTable, FederationSyncEngine.outboxTable,
                               FederationSyncEngine.outboundFenceTable]),
                (.cloudKit, [CKSideSchema.pendingSkewTable, CKSideSchema.outboxTable,
                             CKSideSchema.outboundFenceTable])
            ]
            for engine in foreignEngines where state.kind != engine.kind {
                let recorded = try await store.state(for: engine.kind)
                #expect(recorded == nil, "the erasure recorded the \(engine.kind.rawValue) engine: \(String(describing: recorded))")
                for table in engine.tables {
                    let exists = try await device.storage.tableExists(table)
                    #expect(!exists, "the erasure created \(table) for an engine that was never initialized")
                }
            }
            if let kind = state.kind {
                let recorded = try await store.state(for: kind)
                #expect(recorded == .initialized, "the erasure changed the \(kind.rawValue) lifecycle: \(String(describing: recorded))")
            }
        }
    }

    /// The batch boundary. 450 covered canonical keys expand to 900 bound spellings
    /// (each UUID's uppercase and lowercase text), not to 900 stored entries: the queue holds one
    /// entry per covered key, 450 in all. Under the 449-key batch rule the drop binds 898 spellings
    /// and the table name in its first batch (899 values), then 2 spellings and the table name in
    /// its second (3 values). Both totals are at most 900. The test pins those shapes; it asserts
    /// no equivalence to `InList.chunkSize`. Two controls (an unrelated key, and a same-key entry of
    /// another table) bring the queue to 452 entries, below the cap of 512, so no eviction runs.
    /// The 450 canonical rows come from the public `BundleStore.insert` and the entries from the
    /// public `PendingSkewQueue.enqueue`; the backend is the on-disk SQLite estate. The predicates
    /// are read from the spy, the drop's own statements.
    /// No Rust twin by name: covered by `covered_pending_skew_retires_with_erasure`, which checks the 449-key batch split.
    @Test func coveredPendingSkewRetiresWithErasureAtBatchBoundary() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("pending-boundary")
            let spy = FaultingStorage(wrapping: device.storage)
            let corpus = try await Corpus(storage: spy)
            try await initializeEngine(.federationDisabled, on: spy)
            let pending = FederationSyncEngine.pendingSkewTable
            let chunks = (0..<450).map { index in
                Chunk(sourceID: Self.boundarySource, startOffset: index, length: 1,
                      text: "Boundary chunk \(index) keeps its own text.",
                      hlc: HLC(physicalTime: EpochMillis.from(tIngest), logicalCount: Int32(index), nodeID: 1))
            }
            try await BundleStore(storage: spy).insert(chunks, now: tIngest)
            let covered = Set(chunks.map(\.id))
            let spellings = covered.flatMap { [$0.uuidString, $0.uuidString.lowercased()] }
            try #require(Set(spellings).count == 900, "precondition: every key needs a letter so both spellings differ")
            let unrelated = UUID()
            // One bulk-write bracket around the 452 single-entry commits, so no
            // WAL checkpoint runs per commit.
            try await spy.withBulkWrites {
                for chunk in chunks {
                    try await PendingSkewQueue.enqueue(
                        heldRecord(table: "chunks", rowKey: chunk.id, millis: PendingSkewClock.later, schemaVersion: 3),
                        to: spy, sideTable: pending, now: tExpunge)
                }
                try await PendingSkewQueue.enqueue(
                    heldRecord(table: "chunks", rowKey: unrelated, millis: PendingSkewClock.later, schemaVersion: 3),
                    to: spy, sideTable: pending, now: tExpunge)
                try await PendingSkewQueue.enqueue(
                    heldRecord(table: "other_items", rowKey: chunks[0].id, millis: PendingSkewClock.later, schemaVersion: 3),
                    to: spy, sideTable: pending, now: tExpunge)
            }
            let baseline = try await heldEntries(spy.rowStore, sideTable: pending, table: "chunks", rowKeys: covered)
            try #require(baseline.count == 450, "precondition: \(baseline.count) of 450 covered keys held before the erasure")

            let dropsBefore = spy.deleteSyncPredicates(on: pending).count
            let failure = await thrownError {
                try await corpus.expunge(sourceID: Self.boundarySource, now: tExpunge)
            }
            #expect(failure == nil, "the expunge failed: \(String(describing: failure))")
            let drops = Array(spy.deleteSyncPredicates(on: pending).dropFirst(dropsBefore))
            let statements = drops.compactMap(boundSpellings)
            let totals = statements.map { $0.count + 1 }
            #expect(drops.allSatisfy { namesTable($0, "chunks") },
                    "a drop of the pending table did not scope by table_name")
            #expect(statements.map(\.count) == [898, 2],
                    "the drop bound \(statements.map(\.count)) spellings per statement; expected [898, 2] for 450 keys in 449-key batches")
            #expect(totals == [899, 3],
                    "the drop bound \(totals) values per statement, table name included; expected [899, 3]")
            #expect(totals.allSatisfy { $0 <= 900 }, "a drop statement bound more than 900 values: \(totals)")
            #expect(Set(statements.flatMap { $0 }) == Set(spellings),
                    "the drop did not bind both spellings of every covered key")

            let retired = try await heldEntries(device.storage.rowStore, sideTable: pending, table: "chunks", rowKeys: covered)
            #expect(retired.isEmpty, "the expunge left \(retired.count) of 450 covered entries held")
            let kept = try await heldEntries(device.storage.rowStore, sideTable: pending, table: "chunks", rowKeys: [unrelated])
            #expect(kept.count == 1, "the unrelated entry was dropped")
            let sameKeyOther = try await heldEntries(
                device.storage.rowStore, sideTable: pending, table: "other_items", rowKeys: [chunks[0].id])
            #expect(sameKeyOther.count == 1, "the same-key entry of another table was dropped")
        }
    }

    /// Rollback on the disabled Federation backend: a failed pending-skew delete, or an explicit
    /// caller abort after an otherwise valid receive, restores the six snapshotted durable tables: the
    /// chunk text and hash, the corpus root, the erasure row, the outbox, the fence and the held
    /// entries. The in-memory chunk clock is not part of the rollback and is not asserted.
    @Test(arguments: PendingSkewRollback.allCases)
    fileprivate func pendingSkewDropFailureRollsBackErasure(_ rollback: PendingSkewRollback) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("rollback-\(rollback.rawValue)")
            let spy = FaultingStorage(wrapping: device.storage)
            let corpus = try await Corpus(storage: spy)
            try await initializeEngine(.federationDisabled, on: spy)
            try await corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let covered = try await chunkIDs(device.storage, source: sourceS)
            let unaffected = try await chunkIDs(device.storage, source: sourceT)
            let pending = FederationSyncEngine.pendingSkewTable
            try await holdCoveredEntries(covered: covered, unaffected: unaffected, sideTable: pending, on: spy)
            for key in covered {
                try await appendOutbound(key, to: spy)
            }
            let held = try await heldEntries(spy.rowStore, sideTable: pending, table: "chunks", rowKeys: covered)
            try #require(held.count == 3 * covered.count, "precondition: \(held.count) entries held for the covered keys")
            let erasure = try await senderErasureRow()
            let seam = CorpusKitSync.inboundStorage(wrapping: spy)
            let before = try await durableSnapshot(device.storage, sideTable: pending)

            let failure: (any Error)?
            if rollback == .receiveCallerAbort {
                failure = await thrownError {
                    try await receiveThenAbort(seam: seam, erasure: erasure, covered: covered, sideTable: pending)
                }
                #expect(failure is PendingSkewAbort, "the caller's abort did not end the block: \(String(describing: failure))")
            } else {
                spy.arm(table: pending)
                failure = await thrownError {
                    try await applyErasure(rollback.path, corpus: corpus, seam: seam, erasure: erasure)
                }
                spy.disarm()
                try #require(spy.faultCount >= 1, "precondition: the erasure never reached a delete of \(pending)")
                #expect(isOperationalRefusal(failure), "the pending delete's fault did not fail the erasure: \(String(describing: failure))")
            }

            let after = try await durableSnapshot(device.storage, sideTable: pending)
            for table in before.keys.sorted() {
                #expect(after[table] == before[table], "a failed erasure changed \(table)")
            }
        }
    }
}
