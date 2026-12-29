// ReturnHydrationDegradationTests.swift
// §7 fail-loud degradation force-test: forced pool.hydrateBodies.return failure in unionBest.
// Design notes and the stage coverage list: RecallDirectorDegradationTests.swift.

import Testing
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §7 pool.hydrateBodies.return — unionBest step 10.5

@Suite("§7 Degradation — pool.hydrateBodies.return in unionBest", .serialized)
struct ReturnHydrationDegradationTests {

    @Test("forced return hydration: degradedStages contains pool.hydrateBodies.return, hits have empty content")
    func forcedReturnHydration() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "rethyd")
            await kit._inject(returnHydrationError: GeniusLocusKitError.recallLaneUnavailable(.corpus))

            // .structured hydration triggers step 10.5 (it is the failing path
            // because .full uses mmrContentByID which was read at step 9.5).
            let request = GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .structured,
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
            #expect(result.degradedStages.contains("pool.hydrateBodies.return"),
                "degradedStages must contain pool.hydrateBodies.return after forced failure; got \(result.degradedStages)")

            // [2] Query survived — scored IDs still present even if content is empty.
            #expect(!result.hits.isEmpty,
                "query must survive pool.hydrateBodies.return failure; scored IDs must be returned")

            // [3] Returned hits carry empty content fields (hydration failed, bodies absent).
            for hit in result.hits {
                #expect(hit.drawer?.content == "" || hit.drawer == nil,
                    "hit \(hit.id) must carry empty content after return hydration failure; got '\(hit.drawer?.content ?? "<nil drawer>")'")
            }

            // [4] Counter moved.
            #expect(sink.count(name: GLKMetricName.poolHydrateBodiesReturnDegraded) >= 1,
                "glk.recall.pool.hydrateBodies.return_degraded must emit on forced failure")
        }
    }
}
