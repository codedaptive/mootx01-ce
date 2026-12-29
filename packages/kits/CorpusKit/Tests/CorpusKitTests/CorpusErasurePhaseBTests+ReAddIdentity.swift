// Past 150 lines: the ten S-249 cases (the identity of a chunk ingested under an erasure frontier); one spec item's tests.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBTests {
    // MARK: S-249: identity of a chunk ingested under an erasure frontier

    /// The same re-add after a process restart between the expunge and the
    /// re-ingest: the reopened device keeps the old row scrubbed and takes a new id.
    @Test func s249ReAddAfterReopenKeepsTheScrubbedRowAndTakesANewIdentity() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let first = try await makeDevice("s249-reopen", prefix: "corpus-erasure-phase-b-")
            try await first.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let oldIDs = uuidSet(try await chunkRows(first.storage, source: sourceS))
            try #require(!oldIDs.isEmpty, "ingest wrote no chunk rows")
            try await first.corpus.expunge(sourceID: sourceS, now: tExpunge)

            let device = try await reopen(first)
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)

            try await expectReAddTakesNewIdentity(device, text: textS, oldIDs: oldIDs)
        }
    }

    /// The batch import path (`ingestBatch`) takes the same new identity.
    @Test func s249BatchReAddAfterExpungeTakesANewIdentity() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-batch", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingestBatch([(text: textS, sourceID: sourceS, now: tIngest)])
            let oldIDs = uuidSet(try await chunkRows(device.storage, source: sourceS))
            try #require(!oldIDs.isEmpty, "batch ingest wrote no chunk rows")

            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await device.corpus.ingestBatch([(text: textS, sourceID: sourceS, now: tReingest)])

            try await expectReAddTakesNewIdentity(device, text: textS, oldIDs: oldIDs)
        }
    }

    /// Counts follow the rows actually inserted: after an expunge, one
    /// identical re-add and one duplicate of it, the source holds two rows per
    /// chunk (the erased one and the re-added one), not one.
    @Test func s249CountsFollowTheRowsActuallyInserted() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-counts", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let perIngest = try await chunkRows(device.storage, source: sourceS).count
            try #require(perIngest > 0, "ingest wrote no chunk rows")

            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)

            let rows = try await chunkRows(device.storage, source: sourceS)
            #expect(rows.count == 2 * perIngest,
                    "expected \(2 * perIngest) rows (erased and re-added), found \(rows.count)")
            let carrying = rows.filter { rowText($0) == textS }
            #expect(carrying.count == perIngest,
                    "expected \(perIngest) re-added rows carrying the text, found \(carrying.count)")
        }
    }

    /// GUARD. Within one incarnation (no erasure held) a duplicate ingest derives
    /// the same ids and inserts nothing: S-249 keeps CORPUSKIT_SPEC :312-328.
    /// No Rust twin by name: covered by `s249_counts_follow_the_rows_actually_inserted`.
    @Test func s249DuplicateWithinAnIncarnationIsANoOp() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-dup", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let first = try await chunkRows(device.storage, source: sourceS)
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)
            let second = try await chunkRows(device.storage, source: sourceS)
            #expect(uuidSet(first) == uuidSet(second), "a duplicate ingest changed the chunk ids")
            #expect(first.count == second.count, "a duplicate ingest inserted rows")
        }
    }

    /// GUARD. A source with no erasure held keeps today's three-field identity:
    /// the fixture's c1 golden, reached through the ingest path (S-249 item 2).
    @Test func s249SourceWithNoErasureKeepsTheThreeFieldIdentity() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let vector = try chunkVector("c1_no_frontier_three_field")
            let device = try await makeDevice("s249-three-field", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(vector.text, sourceID: vector.sourceId, now: tIngest)
            let rows = try await chunkRows(device.storage, source: vector.sourceId)
            let carrying = rows.filter { rowText($0) == vector.text }
            #expect(uuidSet(carrying) == [vector.expectedUuid],
                    "a source with no erasure held no longer derives the three-field id")
        }
    }

    /// The fixture's c8 and c9 goldens. A local expunge of S mints the
    /// frontier (1800000100000,0,1) on this device through the existing API; a
    /// chunk of S ingested afterwards takes the four-field identity. The
    /// precondition reads the minted stamp, so the golden is for the stamp held.
    @Test func s249FrontierIdentityMatchesTheGoldenVectors() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-golden", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let mintedFold = try await CorpusErasureStore(storage: device.storage).erasureStamp(sourceID: sourceS)
            try #require(mintedFold == HLC(physicalTime: 1_800_000_100_000, logicalCount: 0, nodeID: 1),
                         "precondition: the local expunge minted the frontier the fixture names")
            for name in ["c8_local_expunge_frontier", "c9_local_expunge_frontier_non_ascii"] {
                let vector = try chunkVector(name)
                try await device.corpus.ingest(vector.text, sourceID: vector.sourceId, now: tReingest)
                let rows = try await chunkRows(device.storage, source: vector.sourceId)
                let carrying = rows.filter { rowText($0) == vector.text }
                #expect(uuidSet(carrying) == [vector.expectedUuid], "\(name): wrong four-field id")
            }
        }
    }

    /// GUARD. A pre-erasure chunk delivered after the erasure is covered by its
    /// stamp and scrubbed on arrival (S-249 gate: a late pre-erasure delivery
    /// cannot resurrect).
    /// No Rust twin by name: covered by `g2_late_pre_erasure_chunk_arrives_scrubbed_on_upsert` and `g2_late_pre_erasure_chunk_arrives_scrubbed_on_insert`.
    @Test func s249LatePreErasureDeliveryCannotResurrect() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s249-late-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s249-late-receiver", prefix: "corpus-erasure-phase-b-")
            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let preErasure = try await chunkRows(sender.storage, source: sourceS)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)

            try await shipErasures(from: sender, to: receiver)
            try await shipChunks(preErasure, to: receiver)

            let rows = try await chunkRows(receiver.storage, source: sourceS)
            #expect(!rows.isEmpty, "the late chunk was not stored at all")
            #expect(rows.allSatisfy(isScrubbed), "a late pre-erasure chunk kept its text")
        }
    }

    /// The serial import route (`ingestBatchImport` on InMemory, which has no
    /// file URL for shards) takes the frontier-named identity on re-add, and a
    /// duplicate import in the same incarnation inserts nothing.
    @Test func s249SerialImportReAddTakesTheFrontierNameAndCountsActualInserts() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let corpus = try await Corpus(storage: storage)
            try await expectImportRouteReAddTakesNewIdentity(corpus, storage) { items in
                try await corpus.ingestBatchImport(items)
            }
        }
    }

    /// The sharded import route (`ingestBatchImport` on a file-backed SQLite
    /// estate, which takes the shard fold-in path) takes the same S-249 identity
    /// and the same no-op duplicate.
    @Test func s249ShardedImportReAddTakesTheFrontierNameAndCountsActualInserts() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-sharded", prefix: "corpus-erasure-phase-b-")
            try await expectImportRouteReAddTakesNewIdentity(device.corpus, device.storage) { items in
                try await device.corpus.ingestBatchImport(items)
            }
        }
    }

    /// The legacy queue import route: `enqueueIngestBatchImport` drained on
    /// the import stream takes the same S-249 identity, and a duplicate enqueued
    /// in the same incarnation inserts nothing.
    @Test func s249QueueReAddTakesTheFrontierNameAndCountsActualInserts() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-queue", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.mountIngestQueue()
            try await expectImportRouteReAddTakesNewIdentity(device.corpus, device.storage) { items in
                try await device.corpus.enqueueIngestBatchImport(items)
                let importQueue = try #require(await device.corpus.importQueue)
                try await importQueue.awaitDrain(stream: Corpus.importStreamID, timeout: .seconds(20))
            }
            await device.corpus.dropIngestQueue()
        }
    }
}
