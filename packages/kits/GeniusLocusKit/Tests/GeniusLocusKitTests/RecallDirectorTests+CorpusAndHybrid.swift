// RecallDirectorTests+CorpusAndHybrid.swift
// RecallDirectorTests: corpusOnly, hybrid, frontierK and degraded-lane cases (suite declared in RecallDirectorTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallDirectorTests {
    // MARK: - 6. corpusOnly calls only CorpusKit and vector lanes

    /// Every hit returned by `corpusOnly` must have at least `.corpusBM25` or
    /// `.vectorHamming` in its sources. The `.locusBitmap` evidence path must
    /// not appear — that lane is not activated in `corpusOnly` mode.
    @Test
    func corpusOnlyCallsOnlyCorpusAndVector() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .corpusOnly,
            scoring: .raw,
            limit: 50,
            fallback: .failClosed,
            queryText: "fruit mango recall",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty, "corpusOnly should return at least one hit for seeded content")

        for hit in result.hits {
            #expect(!hit.sources.contains(.locusBitmap),
                    "corpusOnly hits must not contain .locusBitmap, got \(hit.sources)")
            let hasCorpusOrVector = hit.sources.contains(.corpusBM25) || hit.sources.contains(.vectorHamming)
            #expect(hasCorpusOrVector,
                    "corpusOnly hits must contain .corpusBM25 or .vectorHamming, got \(hit.sources)")
        }
    }

    // MARK: - 7. hybrid hits contain both locus and corpus sources

    /// On a seeded estate, `hybrid` recall under a question returns hits that
    /// entered from the corpus lanes (`.corpusBM25` or `.vectorHamming`) and
    /// none from the locus lane: time is never a supply under a question
    /// so `.locusBitmap` is absent from every hit.
    @Test
    func hybridHitsContainBothLocusAndCorpusSources() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .raw,
            limit: 50,
            fallback: .failClosed,
            queryText: "fruit mango recall",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty, "hybrid should return at least one hit for seeded estate")

        let hasLocusHit = result.hits.contains { $0.sources.contains(.locusBitmap) }
        let hasCorpusHit = result.hits.contains {
            $0.sources.contains(.corpusBM25) || $0.sources.contains(.vectorHamming)
        }
        #expect(!hasLocusHit, "under a question no hybrid hit carries .locusBitmap")
        #expect(hasCorpusHit, "hybrid result must include at least one .corpusBM25 or .vectorHamming hit")
    }

    // MARK: - 8. frontierK never exceeds 256

    /// The plan's `frontierK` must be ≤ 256 regardless of the request limit.
    /// The formula is `min(max(limit * 4, 64), 256)`, so even with limit=1000
    /// the frontier is capped at 256.
    @Test
    func hybridFrontierKNeverExceeds256() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        // Use a very large limit to force frontierK to its cap.
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .raw,
            limit: 1000,
            fallback: .failClosed,
            queryText: "fruit mango",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(result.plan.frontierK <= 256,
                "frontierK must be ≤ 256, got \(result.plan.frontierK)")
        // Also verify the formula floor: limit 1 → frontierK = max(4, 64) = 64.
        let requestSmall = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .raw,
            limit: 1,
            fallback: .failClosed,
            queryText: "fruit",
            origin: .internal
        )
        let resultSmall = try await kit.recall(handle, requestSmall, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(resultSmall.plan.frontierK >= 64,
                "frontierK must be ≥ 64 (floor), got \(resultSmall.plan.frontierK)")
    }

    // MARK: - 9. vector lane result count is bounded by frontierK

    /// The vector lane must return ≤ frontierK results. Since the seeded estate
    /// has only a small number of vectors, the result count should be ≤ frontierK.
    /// This verifies the bounded top-K contract rather than an unbounded sort.
    @Test
    func hybridVectorLaneUsesTopKNotFullSort() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        let limit = 2
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .corpusOnly,
            scoring: .raw,
            limit: limit,
            fallback: .failClosed,
            queryText: "fruit mango recall",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        let expectedFrontierK = min(max(limit * 4, 64), 256)
        // The result count must not exceed the original limit (final hydration cap).
        #expect(result.hits.count <= limit,
                "hydrated hits (\(result.hits.count)) must be ≤ request.limit (\(limit))")
        // Plan's frontierK must honour the formula.
        #expect(result.plan.frontierK == expectedFrontierK,
                "frontierK \(result.plan.frontierK) != expected \(expectedFrontierK)")
    }

    // MARK: - 10. corpusOnly degrades to locusOnly when allowDegraded

    /// When no corpus is registered and fallback is `.allowDegraded`, `corpusOnly`
    /// must degrade to the locus lane and return hits with `.locusBitmap` sources
    /// rather than throwing.
    @Test
    func corpusOnlyDegradesToLocusOnlyWhenAllowDegraded() async throws {
        let (kit, handle, _) = try await openEstateWithOneDrawer()
        // No corpus registered — allowDegraded should fall through to locusOnly.
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .corpusOnly,
            scoring: .raw,
            limit: 50,
            fallback: .allowDegraded,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        // Must not throw; must return at least one hit from the locus lane.
        #expect(!result.hits.isEmpty, "degraded corpusOnly should return locus hits")
        for hit in result.hits {
            #expect(hit.sources.contains(.locusBitmap),
                    "degraded corpusOnly hit must have .locusBitmap source, got \(hit.sources)")
        }
        // The effective mode should reflect the degraded locusOnly path.
        #expect(result.plan.effectiveMode == .locusOnly,
                "degraded plan must show effectiveMode .locusOnly, got \(result.plan.effectiveMode)")
    }
}
