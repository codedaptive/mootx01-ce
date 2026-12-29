// Drain write timestamps mirror drain_timestamp_parity_tests.rs: batch-scoped
// coverage/claims, per-job checkpoints, and record-scoped vector filing.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SynapseKit
import Testing
@testable import CorpusKit

@Suite("Drain timestamp parity", .scratchDirectory)
struct DrainTimestampParityTests {
    @Test("A mid-batch remove does not change surviving coverage timestamps")
    func mixedRemoveKeepsAllSurvivingCoverageAtBatchTime() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let lease = try holdTimestampWorker()
        defer { lease.release() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        try await engine.ingest(DrainTime.textB, contentID: "b", now: DrainTime.date(20_000))
        let documents = CorpusDocumentStore(storage: storage)
        try await documents.put(DrainTime.textA, id: "a", now: DrainTime.date(10_000))
        try await documents.put(DrainTime.textC, id: "c", now: DrainTime.date(30_000))
        try await engine.enqueueChangeBatch([
            (.upsert(id: "a", revision: 1, digest: CorpusContentDigest.digest(DrainTime.textA)), nil, DrainTime.first),
            (.remove(id: "b", revision: 2), nil, DrainTime.remove),
            (.upsert(id: "c", revision: 1, digest: CorpusContentDigest.digest(DrainTime.textC)), nil, DrainTime.batch)
        ])
        #expect(try await engine.drainContentQueueOnce() == 3)
        await engine.dropIngestQueue()

        for (id, instant) in [("a", DrainTime.first), ("b", DrainTime.remove), ("c", DrainTime.batch)] {
            try await expectStoredDates(storage, table: "corpus_index_state", dateColumn: "updated_at",
                                        idColumn: "content_id", id: id, expected: instant)
        }
        for (id, filed) in [("a", DrainTime.date(10_000)), ("c", DrainTime.date(30_000))] {
            try await expectStoredDates(storage, table: "vectors", dateColumn: "filed_at",
                                        idColumn: "item_id", id: id, expected: filed)
            try await expectStoredDates(storage, table: "corpus_provider_coverage", dateColumn: "updated_at",
                                        idColumn: "content_id", id: id, expected: DrainTime.batch)
        }
    }

    @Test("Recreated corpus claims use batch time even when the latest job is a remove")
    func recreatedClaimsUseBatchTimeWhenLatestJobIsRemove() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let lease = try holdTimestampWorker()
        defer { lease.release() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        try await engine.ingest(DrainTime.textB, contentID: "b", now: DrainTime.date(20_000))
        try await CorpusDocumentStore(storage: storage)
            .put(DrainTime.textA, id: "a", now: DrainTime.date(10_000))
        try await VectorRepresentationClaims(storage: storage).releaseAllClaims(consumer: "corpus")
        // A last upsert at the maximum would refresh claimed_at and hide the gap.
        try await engine.enqueueChangeBatch([
            (.upsert(id: "a", revision: 1, digest: CorpusContentDigest.digest(DrainTime.textA)), nil, DrainTime.first),
            (.remove(id: "b", revision: 2), nil, DrainTime.batch)
        ])
        #expect(try await engine.drainContentQueueOnce() == 2)
        await engine.dropIngestQueue()
        try await expectStoredDates(storage, table: "corpus_index_state", dateColumn: "updated_at",
                                    idColumn: "content_id", id: "a", expected: DrainTime.first)
        try await expectStoredDates(storage, table: "vector_rep_claims", dateColumn: "claimed_at",
                                    idColumn: "consumer", id: "corpus", expected: DrainTime.batch)
    }

    @Test("Direct indexing retains claim registration at its own write instant")
    func directIndexStillRegistersClaimsAtItsOwnWriteTime() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        try await CorpusDocumentStore(storage: storage)
            .put(DrainTime.textA, id: "a", now: DrainTime.date(10_000))
        try await VectorRepresentationClaims(storage: storage).releaseAllClaims(consumer: "corpus")
        try await engine.indexContent(id: "a", now: DrainTime.first)
        try await expectStoredDates(storage, table: "vector_rep_claims", dateColumn: "claimed_at",
                                    idColumn: "consumer", id: "corpus", expected: DrainTime.first)
    }
}
