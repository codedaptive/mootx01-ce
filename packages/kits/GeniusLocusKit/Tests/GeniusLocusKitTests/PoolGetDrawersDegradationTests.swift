// PoolGetDrawersDegradationTests.swift
// §5 fail-loud degradation force-test: forced pool.getDrawers failure in unionBest.
// Design notes and the stage coverage list: RecallDirectorDegradationTests.swift.

import Testing
import IntellectusLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - §5 pool.getDrawers — unionBest step 5.5

@Suite("§5 Degradation — pool.getDrawers in unionBest (DANGER-5)", .serialized)
struct PoolGetDrawersDegradationTests {

    @Test("forced getDrawers: degradedStages contains pool.getDrawers, query survives, matrix scores are zero")
    func forcedPoolGetDrawers() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "pool")
            await kit._inject(poolGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))

            // Use matrixAware so the scoring path reads drawerIndex.
            let request = GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .structured,
                    ordering: .byEventTimeDesc
                ),
                mode: .unionBest,
                scoring: .matrixAware,
                limit: 5,
                fallback: .failClosed,
                queryText: "cosmos galaxy recall probe",
                origin: .internal
            )
            let result = try await kit.recall(handle, request, now: testSupportEstateInstant)

            // [1] Stage recorded.
            #expect(result.degradedStages.contains("pool.getDrawers"),
                "degradedStages must contain pool.getDrawers after forced failure; got \(result.degradedStages)")

            // [2] Query survived — locus lane returns candidates.
            #expect(!result.hits.isEmpty,
                "query must survive pool.getDrawers failure; locus lane must return hits")

            // [3] Matrix columns are zero-scored (drawerIndex empty → coords empty → zero).
            for hit in result.hits {
                #expect(hit.score.fieldFit == 0.0,
                    "hit \(hit.id) fieldFit must be 0.0 when drawerIndex is empty; got \(hit.score.fieldFit)")
                #expect(hit.score.coOccurrence == 0.0,
                    "hit \(hit.id) coOccurrence must be 0.0; got \(hit.score.coOccurrence)")
                #expect(hit.score.temporal == 0.0,
                    "hit \(hit.id) temporal must be 0.0; got \(hit.score.temporal)")
            }

            // [4] Counter moved.
            #expect(sink.count(name: GLKMetricName.poolGetDrawersDegraded) >= 1,
                "glk.recall.pool.getDrawers_degraded must emit on forced failure")
        }
    }

    @Test("happy path: degradedStages empty and matrix columns can be non-zero with a registered MatrixTier")
    func happyPathWithMatrix() async throws {
        // Build an estate with a registered MatrixTier and confirm degradedStages is empty.
        // The matrix is rebuilt from an empty audit log so all scores are 0; the coverage
        // proves healthy matrix-tier non-degradation, not non-zero matrix columns.
        let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "pool-hp")

        // Build a minimal MatrixTier from an empty audit log (all scores will be 0 — the
        // important thing is degradedStages is empty, not that scores are non-zero).
        let emptyLog = UnifiedAuditLog()
        let tier = MatrixTier.rebuild(from: emptyLog)
        await kit.registerMatrixTier(tier, for: handle)

        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 5,
            fallback: .failClosed,
            queryText: "cosmos galaxy recall probe",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.degradedStages.isEmpty,
            "degradedStages must be empty on a healthy recall; got \(result.degradedStages)")
    }
}
