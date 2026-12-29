// ScoringFallbackDispositionTests.swift
// Degradation §13: a scoring fallback is surfaced as a named degraded stage.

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

// MARK: - §13 Scoring-fallback disposition (P1-2)
//
// Each exposed mode+scoring combo whose requested scoring is not a distinct
// implementation in that lane must SURFACE the fallback as a named degraded
// stage — the caller can read that matrixAware (or rrf) fell back, instead of
// a silent downgrade. The genuinely-implemented combos
// (unionBest+matrixAware, hybrid/corpusOnly+rrf) record NO fallback stage,
// proving the surfacing is specific and not blanket noise.

@Suite("§13 Scoring-fallback disposition — matrixAware/rrf surfaced as degraded", .serialized)
struct ScoringFallbackDispositionTests {

    /// locusOnly + matrixAware → raw ordering; surfaces `locusOnly.matrixAware`.
    @Test("locusOnly + matrixAware surfaces locusOnly.matrixAware degraded stage")
    func locusOnlyMatrixAwareSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-lo-ma")
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .locusOnly,
            scoring: .matrixAware,
            limit: 5,
            fallback: .failClosed,
            queryText: nil,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("locusOnly.matrixAware"),
            "matrixAware on locusOnly must name the raw fallback; got \(result.degradedStages)")
    }

    /// corpusOnly + matrixAware → rrf; surfaces `corpusOnly.matrixAware`.
    @Test("corpusOnly + matrixAware surfaces corpusOnly.matrixAware degraded stage")
    func corpusOnlyMatrixAwareSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-co-ma")
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .corpusOnly,
            scoring: .matrixAware,
            limit: 5,
            fallback: .failClosed,
            queryText: "cosmos galaxy recall probe",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("corpusOnly.matrixAware"),
            "matrixAware on corpusOnly must name the rrf fallback; got \(result.degradedStages)")
    }

    /// hybrid + matrixAware → rrf; surfaces `hybrid.matrixAware`.
    @Test("hybrid + matrixAware surfaces hybrid.matrixAware degraded stage")
    func hybridMatrixAwareSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-hy-ma")
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .hybrid,
            scoring: .matrixAware,
            limit: 5,
            fallback: .failClosed,
            queryText: "cosmos galaxy recall probe",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("hybrid.matrixAware"),
            "matrixAware on hybrid must name the rrf fallback; got \(result.degradedStages)")
    }

    /// unionBest + rrf → raw (buffer.final); surfaces `unionBest.rrf`.
    @Test("unionBest + rrf surfaces unionBest.rrf degraded stage")
    func unionBestRRFSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-ub-rrf")
        let result = try await kit.recall(handle, unionBestRequest(scoring: .rrf), now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("unionBest.rrf"),
            "rrf on unionBest must name the raw fallback; got \(result.degradedStages)")
    }

    /// SUBTLETY GUARD: unionBest + matrixAware is the genuine full weighted
    /// pipeline — NO scoring fallback recorded, even on a fully-wired estate.
    @Test("unionBest + matrixAware records NO scoring fallback (real impl)")
    func unionBestMatrixAwareNoFallback() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-ub-ma")
        let result = try await kit.recall(handle, unionBestRequest(scoring: .matrixAware), now: testSupportEstateInstant)
        #expect(!result.degradedStages.contains("unionBest.rrf"),
            "matrixAware unionBest must not record an rrf fallback; got \(result.degradedStages)")
        #expect(!result.degradedStages.contains("unionBest.matrixAware"),
            "matrixAware unionBest is the real pipeline, not a fallback; got \(result.degradedStages)")
    }

    /// SUBTLETY GUARD: hybrid + rrf is real three-way RRF fusion — NO fallback.
    @Test("hybrid + rrf records NO scoring fallback (real RRF fusion)")
    func hybridRRFNoFallback() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-hy-rrf")
        let result = try await kit.recall(handle, hybridRequest(), now: testSupportEstateInstant)
        #expect(!result.degradedStages.contains("hybrid.matrixAware"),
            "rrf on hybrid is real fusion, not a fallback; got \(result.degradedStages)")
    }

    // MARK: - M3 discriminative fallback disposition

    /// locusOnly + discriminative → raw ordering; surfaces `locusOnly.discriminative`.
    @Test("locusOnly + discriminative surfaces locusOnly.discriminative degraded stage")
    func locusOnlyDiscriminativeSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-lo-disc")
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .locusOnly,
            scoring: .discriminative,
            limit: 5,
            fallback: .failClosed,
            queryText: nil,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("locusOnly.discriminative"),
            "discriminative on locusOnly must record locusOnly.discriminative; got \(result.degradedStages)")
    }

    /// corpusOnly + discriminative → rrf; surfaces `corpusOnly.discriminative`.
    @Test("corpusOnly + discriminative surfaces corpusOnly.discriminative degraded stage")
    func corpusOnlyDiscriminativeSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-co-disc")
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .corpusOnly,
            scoring: .discriminative,
            limit: 5,
            fallback: .failClosed,
            queryText: "cosmos galaxy recall probe",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("corpusOnly.discriminative"),
            "discriminative on corpusOnly must record corpusOnly.discriminative; got \(result.degradedStages)")
    }

    /// hybrid + discriminative → rrf; surfaces `hybrid.discriminative`.
    @Test("hybrid + discriminative surfaces hybrid.discriminative degraded stage")
    func hybridDiscriminativeSurfaces() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-hy-disc")
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .hybrid,
            scoring: .discriminative,
            limit: 5,
            fallback: .failClosed,
            queryText: "cosmos galaxy recall probe",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.contains("hybrid.discriminative"),
            "discriminative on hybrid must record hybrid.discriminative; got \(result.degradedStages)")
    }

    /// SUBTLETY GUARD: unionBest + discriminative is genuinely implemented — NO fallback.
    @Test("unionBest + discriminative records NO scoring fallback (real impl)")
    func unionBestDiscriminativeNoFallback() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "sf-ub-disc")
        let result = try await kit.recall(handle, unionBestRequest(scoring: .discriminative), now: testSupportEstateInstant)
        #expect(!result.degradedStages.contains("unionBest.discriminative"),
            "discriminative on unionBest is a real implementation, not a fallback; got \(result.degradedStages)")
        #expect(!result.degradedStages.contains("unionBest.rrf"),
            "discriminative must not emit unionBest.rrf; got \(result.degradedStages)")
    }
}
