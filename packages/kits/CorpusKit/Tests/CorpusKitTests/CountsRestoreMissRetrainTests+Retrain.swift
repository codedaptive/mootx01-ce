// CountsRestoreMissRetrainTests: retrain tests. The suite and its traits are declared in CountsRestoreMissRetrainTests.swift.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CountsRestoreMissRetrainTests {
    // MARK: - T2
    @Test("T2 non-forced train retrains a slot whose counts row is missing")
    func nonForcedRetrainsMissingRow() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        let clean = try await cleanRetrainCountsOverN(estate)
        try await deleteCountsRow(estate.storage)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.noCountsRow),
                "T2: non-forced train must take the corpus path for a missing counts row; got \(String(describing: decision))")

        let after = try await countsSnapshot(estate.storage)
        #expect(after != nil, "T2: the retrain must publish a counts row")
        #expect(after == clean, "T2: counts must equal a clean retrain over N")
        #expect(try await estate.engine.basisRetrainOwed() == false, "T2: nothing owed after the retrain")
    }

    // MARK: - T3
    @Test("T3 a missing counts row with pending references retrains over N+M without a double fold")
    func pendingReferencesRetrain() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        try await deleteCountsRow(estate.storage)

        try await admitExtra(estate)
        let pending = try await pendingReferenceCount(estate.storage)
        try #require(pending >= Self.extraCount, "setup: ingest must admit >= \(Self.extraCount) pending references, found \(pending)")
        try #require(try await countsSnapshot(estate.storage) == nil,
                     "setup: ingest admission must not write a counts row")
        #expect(try await estate.engine.basisRetrainOwed(),
                "T3: no counts row with pending references must make a retrain owed")

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.noCountsRow),
                "T3: non-forced train must take the corpus path; got \(String(describing: decision))")

        let after = try await countsSnapshot(estate.storage)
        #expect(after?.documentCount == Self.trainedCount + Self.extraCount, "T3: documentCount must be N+M")
        let clean = try await cleanRetrainCounts(recordCount: Self.trainedCount + Self.extraCount)
        #expect(after == clean, "T3: counts must equal a clean retrain over N+M")
        #expect(try await pendingReferenceCount(estate.storage) == 0,
                "T3: no non-subsumed reference may remain after the retrain (no double fold)")
    }

    // MARK: - T4
    @Test("T4a non-forced train retrains a slot whose counts row is the invalidation sentinel")
    func sentinelRetrains() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        let clean = try await cleanRetrainCountsOverN(estate)
        try await writeSentinel(estate.storage)

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.noCountsRow),
                "T4a: the sentinel is a restore miss; got \(String(describing: decision))")
        let after = try await countsSnapshot(estate.storage)
        #expect(after == clean, "T4a: counts must equal a clean retrain over N")
    }

    @Test("T4b non-forced train retrains a slot whose counts frame is the previous codec version")
    func staleFrameRetrains() async throws {
        let estate = try await makeTrainedEstate(recordCount: Self.trainedCount)
        defer { Task { await estate.storage.close() } }
        let clean = try await cleanRetrainCountsOverN(estate)
        // Byte 4 is the frame's format-version byte (4-byte magic, then version),
        // the shape an estate written by the previous codec presents.
        try await rewriteCountsBlob(estate.storage) { counts in
            var bytes = [UInt8](counts)
            bytes[4] = basisFormatVersion &- 1
            return Data(bytes)
        }

        _ = try await estate.engine.trainTrainableSlots(now: Self.trainNow)
        let decision = await estate.engine._trainingPathDecision(for: Self.riModelID)
        #expect(decision == .corpus(.noCountsRow),
                "T4b: a stale counts frame is a restore miss; got \(String(describing: decision))")
        let after = try await countsSnapshot(estate.storage)
        #expect(after == clean, "T4b: counts must equal a clean retrain over N")
    }
}
