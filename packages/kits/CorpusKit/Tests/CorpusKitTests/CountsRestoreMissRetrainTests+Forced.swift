// CountsRestoreMissRetrainTests: forced tests. The suite and its traits are declared in CountsRestoreMissRetrainTests.swift.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CountsRestoreMissRetrainTests {
    // MARK: - T5
    @Test("T5a forced train over a missing counts row records noCountsRow")
    func forcedMissingRow() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        try await deleteCountsRow(estate.storage)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow, force: true)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.noCountsRow),
                "T5a: forced train over a missing counts row; got \(String(describing: decision))")
    }

    @Test("T5b forced train over the sentinel with pending references records noCountsRow")
    func forcedSentinelWithPending() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        try await admitExtra(estate)
        let pending = try await pendingReferenceCount(estate.storage)
        try #require(pending >= Self.extraCount, "setup: ingest must admit >= \(Self.extraCount) pending references, found \(pending)")
        try await writeSentinel(estate.storage)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow, force: true)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.noCountsRow),
                "T5b: the restore miss must be decided before the fold-safe guard; got \(String(describing: decision))")
    }

    // MARK: - T6
    @Test("T6 control: counts present, non-forced train skips the slot")
    func countsPresentSkips() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        #expect(try await estate.engine.basisRetrainOwed() == false, "T6: nothing owed")
        let before = try #require(try await basisRow(estate.storage), "setup: no basis row")

        let digests = try await estate.engine.trainTrainableSlots(now: Self.trainNow)
        #expect(await estate.engine._trainingPathDecision(for: Self.riModelID) == nil,
                "T6: a skipped slot records no decision")
        #expect(digests[Self.riModelID] == CorpusContentDigest.digest(before.basis),
                "T6: the returned digest is the current one")
        let after = try #require(try await basisRow(estate.storage), "T6: basis row vanished")
        #expect(after.trainedAt == before.trainedAt, "T6: basis trainedAt unchanged (no republish)")
        #expect(after.basis == before.basis, "T6: basis bytes unchanged")
    }

    // MARK: - T7
    @Test("T7 forced train with the basis row absent and the digest set records firstTrain")
    func basisAbsentForcedFirstTrain() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        // The slot keeps its in-memory digest; only the persisted basis goes.
        try await BasisStore(storage: estate.storage).deleteAll()

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow, force: true)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.firstTrain),
                "T7: basis row absent is a first train; got \(String(describing: decision))")
    }
}
