// DenseLaneHappyPathTests.swift
// DenseLaneStatus §3: denseLaneStatus is nil when the dense lane ran and produced hits.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import CorpusKitWholeRecordDense
@testable import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - §3 Happy path (hits)

@Suite("§3 DenseLaneStatus — happy path", .serialized)
struct DenseLaneHappyPathTests {

    /// With a float-capable corpus and indexed content, denseLaneStatus must be
    /// nil (the lane ran and contributed hits → no dark marker).
    @Test("denseLaneStatus is nil when dense lane ran and produced hits")
    func denseLaneStatusNilOnHits() async throws {
        let (kit, handle, _) = try await openEstateWithFloatCorpusAndIngest()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            queryText: "dense float lane test content",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)

        // Dense lane ran and produced hits → no dark marker.
        #expect(result.denseLaneStatus == nil,
            "denseLaneStatus must be nil when dense lane produced hits; got '\(result.denseLaneStatus ?? "nil")'")
    }
}
