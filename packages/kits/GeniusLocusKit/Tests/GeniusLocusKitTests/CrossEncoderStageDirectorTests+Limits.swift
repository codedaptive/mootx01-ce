// CrossEncoderStageDirectorTests+Limits.swift
//
// CrossEncoderStageDirectorTests: the manifest limit clamps, the engine re-attempt and
// the degrade paths
// (suite declared in CrossEncoderStageDirectorTests.swift; fakes in CrossEncoderStageTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension CrossEncoderStageDirectorTests {

    // slow: real recall from the shared 200-row golden-input estate exercises the pool/head/span clamps together.
    @Test("the manifest limits clamp the pool, head and spans")
    func manifestLimits() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-limits")
        try await kit.provisionCrossEncoderLimits(pool: 8, head: 4, spans: 1, for: handle)
        #expect(await kit.provisionedCrossEncoderLimits(profile: .minilmL6, effort: .low, for: handle) == CrossEncoderLimits(pool: 8, head: 4, spans: 1))
        // The manifest may raise the pool and head up to the ceiling; spans
        // clamp to the profile.
        try await kit.provisionCrossEncoderLimits(pool: 500, head: 400, spans: 9, for: handle)
        #expect(await kit.provisionedCrossEncoderLimits(profile: .minilmL6, effort: .low, for: handle) == CrossEncoderLimits(pool: 500, head: 400, spans: 3))
        try await kit.provisionCrossEncoderLimits(pool: 9_000, head: 9_000, spans: 1, for: handle)
        #expect(await kit.provisionedCrossEncoderLimits(profile: .minilmL6, effort: .low, for: handle) == CrossEncoderLimits(pool: 512, head: 512, spans: 1))
        try await kit.provisionCrossEncoderLimits(pool: 8, head: 4, spans: 1, for: handle)
        let log = ScoreLog()
        await kit.registerPairScorer(FakePairScorer(favored: "none", log: log, failing: false), for: handle)
        let applied = try await kit.recall(handle, request(limit: 5, directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        let report = try #require(applied.crossEncoder)
        #expect(report.status == .applied)
        #expect((report.pool, report.head, report.spans) == (8, 4, 1))
        #expect(applied.hits.count == 5)
        let calls = await log.calls
        #expect(calls.count == 4)
        #expect(calls.allSatisfy { $0.spans.count == 1 })
    }

    // slow: engine re-attempt is checked through the real rerank call on the shared 200-row golden-input recall pool.
    @Test("an applied rerank re-attempts the Neural Engine once before it scores, for a scorer on the GPU fallback")
    func rerankReattemptsTheEngine() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-reattempt")
        try await kit.provisionCrossEncoderLimits(pool: 8, head: 4, spans: 1, for: handle)
        let scorer = FallbackPlacedPairScorer()
        await kit.registerPairScorer(scorer, for: handle)
        let applied = try await kit.recall(handle, request(limit: 5, directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        #expect(applied.crossEncoder?.status == .applied)
        #expect(scorer.reattempts == 1, "one re-attempt per rerank lane, not one per hit")
    }

    // slow: all four refusal paths preserve the appropriate incoming order from the unchanged 200-row golden-input estate.
    @Test("an unknown profile, no query text, no model and a failing scorer degrade with the incoming order")
    func degrades() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-degrade")
        let plain = try await kit.recall(handle, request(directive: nil), now: Self.t0.addingTimeInterval(3_600))
        // An apply with a packaged profile widens the lanes to the pool, so
        // its incoming order is the pool-wide page; a degrade hands back the
        // caller's cut of THAT page. An unknown profile never widens.
        let wide = try await poolPage(kit, handle)
        let poolHead = Array(wide.hits.prefix(20).map(\.id))

        let unknown = try await kit.recall(handle, request(directive: RerankDirective(action: .apply, profileID: "nope-v9")), now: Self.t0.addingTimeInterval(3_600))
        #expect(unknown.hits.map(\.id) == plain.hits.map(\.id))
        #expect(unknown.crossEncoder?.status == .degraded)
        #expect(unknown.crossEncoder?.reason == CrossEncoderStage.Reason.profileUnknown)
        #expect(unknown.degradedStages.contains(CrossEncoderStage.degradedStage))

        let noModel = try await kit.recall(handle, request(directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        #expect(noModel.hits.map(\.id) == poolHead)
        #expect(noModel.crossEncoder?.status == .degraded)
        // Without MOOTX01_CROSS_ENCODER the activation returns `capabilityOff`;
        // with it, it tries to load the model and returns `modelUnavailable`
        // because no resolver is wired in this test configuration.
#if MOOTX01_CROSS_ENCODER
        #expect(noModel.crossEncoder?.reason == CrossEncoderStage.Reason.modelUnavailable)
#else
        #expect(noModel.crossEncoder?.reason == CrossEncoderStage.Reason.capabilityOff)
#endif
        #expect(await kit.isPairScorerRegistered(for: handle) == false)

        let noQuery = try await kit.recall(handle, request(query: nil, directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        #expect(noQuery.crossEncoder?.status == .degraded)
        #expect(noQuery.crossEncoder?.reason == CrossEncoderStage.Reason.noQueryText)

        let log = ScoreLog()
        await kit.registerPairScorer(FakePairScorer(favored: "none", log: log, failing: true), for: handle)
        let failed = try await kit.recall(handle, request(directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        #expect(failed.hits.map(\.id) == poolHead)
        #expect(failed.crossEncoder?.status == .degraded)
        #expect(failed.crossEncoder?.reason == CrossEncoderStage.Reason.scorerFailed)
        #expect(failed.degradedStages.contains(CrossEncoderStage.degradedStage))
    }
}
