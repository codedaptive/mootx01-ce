// MMRHydrationDegradationTests.swift
// §6 fail-loud degradation force-test: forced pool.hydrateBodies.mmr failure in unionBest.
// Design notes and the stage coverage list: RecallDirectorDegradationTests.swift.

import Testing
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §6 pool.hydrateBodies.mmr — unionBest step 9.5

@Suite("§6 Degradation — pool.hydrateBodies.mmr in unionBest", .serialized)
struct MMRHydrationDegradationTests {

    @Test("forced MMR hydration: degradedStages contains pool.hydrateBodies.mmr, query survives via Jaccard proxy")
    func forcedMMRHydration() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "mmr")
            await kit._inject(mmrHydrationError: GeniusLocusKitError.recallLaneUnavailable(.corpus))

            // Use .full hydration so step 9.5 actually fires (it is guarded by .full level).
            let request = GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .full,
                    ordering: .byEventTimeDesc
                ),
                mode: .unionBest,
                scoring: .rrf,
                limit: 5,
                fallback: .failClosed,
                queryText: "cosmos galaxy recall probe",
                origin: .internal
            )
            let result = try await kit.recall(handle, request, now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("pool.hydrateBodies.mmr"),
                "degradedStages must contain pool.hydrateBodies.mmr after forced failure; got \(result.degradedStages)")

            // [2] Query survived — hits still returned (MMR fell back to Jaccard proxy).
            #expect(!result.hits.isEmpty,
                "query must survive pool.hydrateBodies.mmr failure; MMR Jaccard proxy must produce hits")

            // [3] Counter moved.
            #expect(sink.count(name: GLKMetricName.poolHydrateBodiesMMRDegraded) >= 1,
                "glk.recall.pool.hydrateBodies.mmr_degraded must emit on forced failure")
        }
    }
}
