// CorpusContentEngineTests: released estate tests. The suite and its traits are declared in CorpusContentEngineTests.swift.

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
    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_ingest_takes_no_lane_one_claim_or_row.
    @Test func releasedEstateIngestTakesNoLaneOneClaimOrRow() async throws {
        let (engine, store, storage) = try await releasedFloatEstate()
        try await store.put("harbour ferry and lantern", id: "direct", now: now)
        try await engine.indexContent(id: "direct", now: now)

        #expect(try await engine.coveredCount(modelID: "random-indexing-v1") == 3)
        #expect(try await !VectorRepresentationClaims(storage: storage)
            .claims(consumer: "corpus").contains(releasedModelLaneOne))
        #expect(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
    }

    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_batch_index_takes_no_lane_one_claim_or_row.
    @Test func releasedEstateBatchIndexTakesNoLaneOneClaimOrRow() async throws {
        let (engine, store, storage) = try await releasedFloatEstate()
        try await store.put("harbour ferry and lantern", id: "new-record", now: now.addingTimeInterval(1))
        try await engine.reindex(now: now.addingTimeInterval(1))

        #expect(try await !VectorRepresentationClaims(storage: storage)
            .claims(consumer: "corpus").contains(releasedModelLaneOne))
        #expect(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
        #expect(try await storage.rowStore.query(
            table: "vectors", where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text("random-indexing-v1")),
                .eq(Column(table: "vectors", name: "vector_index"), .int(0)),
                .eq(Column(table: "vectors", name: "item_id"), .text("new-record"))
            ]), orderBy: [], limit: nil, offset: nil).count == 1)
    }

    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_queue_job_prepare_takes_no_lane_one_claim_or_row.
    /// Preparation writes claims and vector rows before returning checkpoints for the batch commit.
    @Test func releasedEstateQueueJobPrepareTakesNoLaneOneClaimOrRow() async throws {
        let (engine, store, storage) = try await releasedFloatEstate()
        let record = try await store.put("harbour ferry and lantern", id: "queued-prepare", now: now)
        let job = ContentIndexJob(
            change: .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: "queued-prepare-cursor")
        _ = try await engine.prepareQueueJob(job, now: now, contentAlreadyPrepared: false)

        #expect(try await !VectorRepresentationClaims(storage: storage)
            .claims(consumer: "corpus").contains(releasedModelLaneOne))
        #expect(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
        #expect(try await storage.rowStore.query(
            table: "vectors", where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text("random-indexing-v1")),
                .eq(Column(table: "vectors", name: "model_version"), .text("1.1.0")),
                .eq(Column(table: "vectors", name: "vector_index"), .int(0)),
                .eq(Column(table: "vectors", name: "item_id"), .text("queued-prepare"))
            ]), orderBy: [], limit: nil, offset: nil).count == 1)
    }

    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_drain_takes_no_lane_one_claim_or_row.
    @Test func releasedEstateDrainTakesNoLaneOneClaimOrRow() async throws {
        let (engine, store, storage) = try await releasedFloatEstate()
        try await engine.mountIngestQueue()
        let worker = try #require(await engine.ingestDrainWorker)
        worker.cancel()
        await worker.value
        let record = try await store.put("harbour ferry and lantern", id: "queued", now: now)
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: "queued-1", writeInstant: now)
        #expect(try await engine.drainContentQueueOnce() == 1)
        await engine.dropIngestQueue()

        #expect(try await engine.coveredCount(modelID: "random-indexing-v1") == 3)
        #expect(try await !VectorRepresentationClaims(storage: storage)
            .claims(consumer: "corpus").contains(releasedModelLaneOne))
        #expect(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
    }

    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_backfill_takes_no_lane_one_claim_or_row.
    @Test func releasedEstateBackfillTakesNoLaneOneClaimOrRow() async throws {
        let (engine, _, storage) = try await releasedFloatEstate()
        let deleted = try await storage.rowStore.delete(
            table: "corpus_provider_coverage", where: .and([
                .eq(Column(table: "corpus_provider_coverage", name: "content_id"), .text("seed-a")),
                .eq(Column(table: "corpus_provider_coverage", name: "model_id"), .text("random-indexing-v1"))
            ]))
        try #require(deleted == 1)
        try #require(try await engine.coveredCount(modelID: "random-indexing-v1") == 1)

        #expect(try await engine.backfillProviderCoverage(now: now) == 1)
        #expect(try await !VectorRepresentationClaims(storage: storage)
            .claims(consumer: "corpus").contains(releasedModelLaneOne))
        #expect(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
    }

    /// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: released_estate_recompose_writes_no_lane_one_row.
    @Test func releasedEstateRecomposeWritesNoLaneOneRow() async throws {
        let (engine, _, storage) = try await releasedFloatEstate()
        let recomposed = try await engine.recomposeDenseVector(id: "seed-a")
        // true: the record resolves; the released slot is skipped, not missing.
        #expect(recomposed)

        #expect(try await storage.rowStore.query(
            table: "vectors", where: releasedModelFloatRows, orderBy: [], limit: nil, offset: nil).isEmpty)
        #expect(try await !VectorRepresentationClaims(storage: storage)
            .claims(consumer: "corpus").contains(releasedModelLaneOne))
    }
}
