// CorpusOnlyGetDrawersDegradationTests.swift
// §9 fail-loud degradation force-test: forced corpusOnly.getDrawers failure in the corpusOnly lane.
// Design notes and the stage coverage list: RecallDirectorDegradationTests.swift.

import Testing
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §9 corpusOnly.getDrawers — corpusOnly lane

@Suite("§9 Degradation — corpusOnly.getDrawers in corpusOnly lane", .serialized)
struct CorpusOnlyGetDrawersDegradationTests {

    @Test("forced corpusOnly getDrawers: degradedStages contains corpusOnly.getDrawers, query degrades gracefully")
    func forcedCorpusOnlyGetDrawers() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "co-gd")
            await kit._inject(corpusOnlyGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            let result = try await kit.recall(handle, corpusOnlyRequest(), now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("corpusOnly.getDrawers"),
                "degradedStages must contain corpusOnly.getDrawers after forced failure; got \(result.degradedStages)")

            // [2] Counter moved.
            #expect(sink.count(name: GLKMetricName.corpusOnlyGetDrawersDegraded) >= 1,
                "glk.recall.corpusOnly.getDrawers_degraded must emit on forced failure")
        }
    }
}
