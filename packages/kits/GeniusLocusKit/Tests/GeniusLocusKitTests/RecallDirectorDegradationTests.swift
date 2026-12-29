// RecallDirectorDegradationTests.swift
//
// Force-tests for the P1 fail-loud degradation contract.
//
// Each test injects a failure through a single-use test seam, then verifies
// that the query survives, the correct stage name appears in
// `GLKRecallResult.degradedStages`, the Intellectus counter moves, and that
// no fake scores or phantom evidence appear on returned hits.
//
// Happy-path assertions (no degradation when seam is clear) are included
// alongside each failure case to ensure the seam does not alter normal
// behaviour.
//
// COVERAGE (GENIUSLOCUSKIT_SPEC § FAIL_LOUD, Degradation contract and stage table):
//
// §1  vectorHamming.findNearest — unionBest (#57): forced findNearest failure
// §2  vectorHamming.findNearest — hybrid (#54): forced findNearest failure
// §3  vectorHamming.findNearest — corpusOnly (#53): forced findNearest failure
// §4  corpus.embed — compileSketch (#56): forced embed failure
// §5  pool.getDrawers — unionBest step 5.5 (#58): forced getDrawers failure
// §6  pool.hydrateBodies.mmr — unionBest step 9.5 (#59): forced hydration failure
// §7  pool.hydrateBodies.return — unionBest step 10.5 (#60): forced hydration failure
// §8  hybrid.getDrawers — hybrid lane (#55): forced getDrawers failure
// §9  corpusOnly.getDrawers — corpusOnly lane (#61): forced getDrawers failure
//
// §10 Happy path — degradedStages always empty when no seam fires
// §11 Counter gate — each degraded stage emits its own metric name; counters
//     increment per forced failure (integration group:
//     Tests/Integration/GeniusLocusKitIntegrationTests/DegradationCounterGateTests.swift)
// §13 Scoring-fallback disposition — matrixAware/rrf surfaced as degraded
// §14 corpusOnly allowDegraded stage vocabulary
// §11 (separate suite) LocusKit recall internal-read failures (P0-5 sites 1-5)
//
// §1-§4 live in this file. §5-§9 live in PoolGetDrawersDegradationTests.swift,
// MMRHydrationDegradationTests.swift, ReturnHydrationDegradationTests.swift,
// HybridGetDrawersDegradationTests.swift and CorpusOnlyGetDrawersDegradationTests.swift;
// §14 in CorpusOnlyAllowDegradedVocabularyTests.swift.
// §10, §13 and the LocusKit internal-read suite live in
// DegradedStagesHappyPathTests.swift, ScoringFallbackDispositionTests.swift and
// LocusRecallInternalReadDegradationTests.swift, and the §11 counter gate in
// DegradationCounterGateTests.swift (integration). The helpers these suites
// share, `openFullyWiredEstate` and `unionBestRequest`, live in
// GeniusLocusKitTestSupport; `hybridRequest` and `corpusOnlyRequest` have their
// own files in this test module.
//
// INTELLECTUS LOCK: all tests that toggle Intellectus or call GLK methods
// that cross telemetry emit sites hold withIntellectusLock for their entire
// duration.

import Testing
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §1 vectorHamming.findNearest — unionBest

@Suite("§1 Degradation — vectorHamming.findNearest in unionBest", .serialized)
struct VectorHammingDegradationUnionBestTests {

    @Test("forced findNearest: degradedStages contains vectorHamming.findNearest, query survives, no vector evidence")
    func forcedFindNearestUnionBest() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "ub-vec")
            // Inject the failure seam (single-use).
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            let result = try await kit.recall(handle, unionBestRequest(), now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("vectorHamming.findNearest"),
                "degradedStages must contain vectorHamming.findNearest after forced failure; got \(result.degradedStages)")

            // [2] Query survived — locus lane still returns hits.
            #expect(!result.hits.isEmpty,
                "query must survive vectorHamming.findNearest failure and return locus hits")

            // [3] No fake vectorHamming evidence on any hit: the lane proposed
            // nothing. The `vector` column may still carry a value, because the
            // back-fill measures every row's stored engram against the query
            // independently of the lane's search (a column
            // is measured for every row; 0 means low similarity).
            for hit in result.hits {
                #expect(!hit.sources.contains(.vectorHamming),
                    "hit \(hit.id) must NOT carry vectorHamming evidence after forced failure; sources: \(hit.sources)")
            }

            // [4] Counter moved.
            #expect(sink.count(name: GLKMetricName.vectorHammingDegraded) >= 1,
                "glk.recall.vectorHamming.findNearest_degraded must emit on forced failure")
        }
    }

    @Test("happy path: degradedStages is empty when no seam fires in unionBest")
    func happyPathUnionBest() async throws {
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "ub-vec-hp")
        let result = try await kit.recall(handle, unionBestRequest(scoring: .matrixAware), now: testSupportEstateInstant)
        #expect(result.degradedStages.isEmpty,
            "degradedStages must be empty on a healthy recall; got \(result.degradedStages)")
    }
}

// MARK: - §2 vectorHamming.findNearest — hybrid

@Suite("§2 Degradation — vectorHamming.findNearest in hybrid", .serialized)
struct VectorHammingDegradationHybridTests {

    @Test("forced findNearest: degradedStages contains vectorHamming.findNearest, hybrid query survives")
    func forcedFindNearestHybrid() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "hy-vec")
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            let result = try await kit.recall(handle, hybridRequest(), now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("vectorHamming.findNearest"),
                "degradedStages must contain vectorHamming.findNearest in hybrid; got \(result.degradedStages)")

            // [2] Query survived (locus lane always present in hybrid).
            #expect(!result.hits.isEmpty,
                "hybrid query must survive vectorHamming.findNearest failure; locus lane must produce hits")

            // [3] No fake vectorHamming evidence.
            for hit in result.hits {
                #expect(!hit.sources.contains(.vectorHamming),
                    "hit \(hit.id) must NOT carry vectorHamming evidence after forced failure in hybrid")
            }

            // [4] Counter moved.
            #expect(sink.count(name: GLKMetricName.vectorHammingDegraded) >= 1,
                "glk.recall.vectorHamming.findNearest_degraded must emit in hybrid on forced failure")
        }
    }
}

// MARK: - §3 vectorHamming.findNearest — corpusOnly

@Suite("§3 Degradation — vectorHamming.findNearest in corpusOnly", .serialized)
struct VectorHammingDegradationCorpusOnlyTests {

    @Test("forced findNearest: degradedStages contains vectorHamming.findNearest, corpusOnly survives on BM25")
    func forcedFindNearestCorpusOnly() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "co-vec")
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            let result = try await kit.recall(handle, corpusOnlyRequest(), now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("vectorHamming.findNearest"),
                "degradedStages must contain vectorHamming.findNearest in corpusOnly; got \(result.degradedStages)")

            // [2] No fake vectorHamming evidence on any hit.
            for hit in result.hits {
                #expect(!hit.sources.contains(.vectorHamming),
                    "hit \(hit.id) must NOT carry vectorHamming evidence after forced failure in corpusOnly")
            }

            // [3] Counter moved.
            #expect(sink.count(name: GLKMetricName.vectorHammingDegraded) >= 1,
                "glk.recall.vectorHamming.findNearest_degraded must emit in corpusOnly on forced failure")
        }
    }
}

// MARK: - §4 corpus.embed — compileSketch

@Suite("§4 Degradation — corpus.embed in compileSketch", .serialized)
struct CorpusEmbedDegradationTests {

    @Test("forced embed: degradedStages contains corpus.embed, query survives on locus/BM25")
    func forcedEmbedUnionBest() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "embed")
            await kit._inject(embedError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            let result = try await kit.recall(handle, unionBestRequest(), now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("corpus.embed"),
                "degradedStages must contain corpus.embed after forced embed failure; got \(result.degradedStages)")

            // [2] Query survived — locus lane present.
            #expect(!result.hits.isEmpty,
                "query must survive corpus.embed failure; locus lane must return hits")

            // [3] No fake vectorHamming or vectorDense evidence (embed nil → no engram → no vector hits).
            for hit in result.hits {
                #expect(!hit.sources.contains(.vectorHamming),
                    "hit \(hit.id) must NOT carry vectorHamming evidence after embed failure")
                #expect(hit.score.vector == 0.0,
                    "hit \(hit.id) vector score must be 0.0 after embed failure; got \(hit.score.vector)")
            }

            // [4] Counter moved.
            #expect(sink.count(name: GLKMetricName.corpusEmbedDegraded) >= 1,
                "glk.recall.corpus.embed_degraded must emit on forced embed failure")
        }
    }
}
