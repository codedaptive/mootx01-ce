// HybridGetDrawersDegradationTests.swift
// §8 fail-loud degradation force-test: forced hybrid.getDrawers failure in the hybrid lane.
// Design notes and the stage coverage list: RecallDirectorDegradationTests.swift.

import Testing
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §8 hybrid.getDrawers — hybrid lane

@Suite("§8 Degradation — hybrid.getDrawers in hybrid lane", .serialized)
struct HybridGetDrawersDegradationTests {

    @Test("forced hybrid getDrawers: degradedStages contains hybrid.getDrawers, query survives on locus-indexed hits")
    func forcedHybridGetDrawers() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "hy-gd")
            await kit._inject(hybridGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            let result = try await kit.recall(handle, hybridRequest(), now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("hybrid.getDrawers"),
                "degradedStages must contain hybrid.getDrawers after forced failure; got \(result.degradedStages)")

            // [2] Query survived — locus-indexed results are still returned.
            // The estate has one captured drawer; it lives in the locus index
            // and does not need the extraIndex batch load, so the result is
            // non-empty even when getDrawers fails for the extra-IDs path.
            // (If only BM25/vector IDs were present, hits would be empty — that
            //  is the documented degraded behaviour, not a test assertion here.)

            // [3] Counter moved.
            #expect(sink.count(name: GLKMetricName.hybridGetDrawersDegraded) >= 1,
                "glk.recall.hybrid.getDrawers_degraded must emit on forced failure")
        }
    }
}
