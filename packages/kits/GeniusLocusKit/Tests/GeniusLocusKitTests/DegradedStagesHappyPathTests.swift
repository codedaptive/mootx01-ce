// DegradedStagesHappyPathTests.swift
// Degradation §10: degradedStages stays empty in every mode when no seam fires.

import Testing
import Foundation
import LocusKit
@testable import LocusKit
import CorpusKit
@testable import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §10 Happy path: degradedStages always empty when no seam fires

@Suite("§10 Degradation — happy path: degradedStages empty across all modes")
struct DegradedStagesHappyPathTests {

    @Test("unionBest happy path: degradedStages is empty")
    func unionBestHappyPath() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "hp-ub")
        let result = try await kit.recall(handle, unionBestRequest(scoring: .matrixAware), now: testSupportEstateInstant)
        #expect(result.degradedStages.isEmpty,
            "degradedStages must be empty on healthy unionBest; got \(result.degradedStages)")
    }

    @Test("hybrid happy path: degradedStages is empty")
    func hybridHappyPath() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "hp-hy")
        let result = try await kit.recall(handle, hybridRequest(), now: testSupportEstateInstant)
        #expect(result.degradedStages.isEmpty,
            "degradedStages must be empty on healthy hybrid; got \(result.degradedStages)")
    }

    @Test("corpusOnly happy path: degradedStages is empty")
    func corpusOnlyHappyPath() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "hp-co")
        let result = try await kit.recall(handle, corpusOnlyRequest(), now: testSupportEstateInstant)
        #expect(result.degradedStages.isEmpty,
            "degradedStages must be empty on healthy corpusOnly; got \(result.degradedStages)")
    }

    @Test("locusOnly happy path: degradedStages is empty")
    func locusOnlyHappyPath() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "hp-lo")
        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .locusOnly,
            scoring: .rrf,
            limit: 5,
            fallback: .failClosed,
            queryText: nil,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.isEmpty,
            "degradedStages must be empty for locusOnly (no corpus/vector stages attempted); got \(result.degradedStages)")
    }
}
