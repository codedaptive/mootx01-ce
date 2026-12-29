// CountsRestoreMissRetrainTests.swift
//
// Counts restore misses (S-158) and forced counts-path publication (B-22), Swift port.
//
// Rule under test. An established trainable slot (digest set, basis row present)
// whose counts row cannot be restored (row absent, empty invalidation sentinel,
// or a counts frame of another codec version) is a restore miss:
//   - `basisRetrainOwed()` answers true when the counts row is absent (B1);
//   - a non-forced `trainTrainableSlots(now:)` retrains the slot on the corpus
//     path and records `.corpus(.noCountsRow)` (B2);
//   - a forced train records `.corpus(.noCountsRow)` before the fold-safe guard,
//     and `.corpus(.firstTrain)` when the basis row is absent (B3).
// The corpus-path retrain must publish counts equal to a clean retrain over the
// same records, so a restore miss heals to the state a fresh estate would hold.
//
// Setup S: attached engine, stock RandomIndexing slot, N = 50 records trained
// by one forced training pass. 50 is the young-basis threshold, so the post-ingest settle
// never retrains; M = 10 extra records stay under the growth gate of 25, so the
// growth clause of the owed check never fires and only the counts clause can.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

// Every test builds Setup S, one training pass over N = 50 records on real SQLite
// (SQLite, not InMemory, so the raw row delete and blob rewrite round-trip as
// stored bytes). N is fixed by the contract (the young-basis threshold: a smaller
// corpus lets the post-ingest settle retrain and hides the behaviour under test).
// T2-T4 read the clean retrain over N from Setup S before the damage; only T3
// builds a second estate, the clean retrain over N+M.
@Suite("counts restore miss retrains", .serialized, .scratchDirectory)
struct CountsRestoreMissRetrainTests {

    // MARK: - B-22 counts-path parity

    @Test("B-22 parity: forced RI with no pending references restores counts")
    func forcedRiZeroPendingRecordsCountsRestore() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        try #require(try await pendingReferenceCount(estate.storage) == 0)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow, force: true)
        #expect(await estate.engine._trainingPathDecision(for: Self.riModelID) == .countsRestore)
    }

    @Test("B-22 parity: counts publication stamps the training instant")
    func countsPathPublicationStampsTrainedAtNow() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        try #require(try await pendingReferenceCount(estate.storage) == 0)
        let before = try #require(try await basisRow(estate.storage))
        try #require(before.trainedAt != Self.trainNow)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow, force: true)
        try #require(await estate.engine._trainingPathDecision(for: Self.riModelID) == .countsRestore)
        let after = try #require(try await basisRow(estate.storage))
        let counts = try #require(try await CorpusProviderCountsStore(storage: estate.storage)
            .load(modelID: Self.riModelID, modelVersion: Self.riModelVersion))
        #expect(after.trainedAt == Self.trainNow)
        #expect(counts.updatedAt == Self.trainNow)
    }

    @Test("B-22 parity: counts publication bumps basis generation")
    func countsPathPublicationBumpsBasisGeneration() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        try #require(try await pendingReferenceCount(estate.storage) == 0)
        let state = CorpusIndexStateStore(storage: estate.storage)
        let before = try await state.basisGeneration()
        #expect(before == 1)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow, force: true)
        try #require(await estate.engine._trainingPathDecision(for: Self.riModelID) == .countsRestore)
        #expect(try await state.basisGeneration() == before + 1)
    }

    // MARK: - T1

    @Test("T1 owed check answers true when the counts row is missing")
    func owedOnMissingRow() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        #expect(try await estate.engine.basisRetrainOwed() == false, "S: trained, not grown, counts present")

        try await deleteCountsRow(estate.storage)
        #expect(try await estate.engine.basisRetrainOwed(),
                "T1: no counts row under the current key must make a retrain owed")
    }

}
