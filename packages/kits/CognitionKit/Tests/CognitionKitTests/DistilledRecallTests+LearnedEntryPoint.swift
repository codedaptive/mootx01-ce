// DistilledRecallTests+LearnedEntryPoint.swift
//
// DistilledRecallTests on the learned entry point: the caller clock reaches
// the scorer deadline, and non-default limits are accepted.

import ContextDistillLib
import Testing
import Foundation
import EngramLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
@testable import CognitionKit
import CognitionKitTestSupport

extension DistilledRecallTests {

    // MARK: - Learned entry point: caller clock reaches the scorer deadline; non-default limits are accepted

    @Test("Learned entry point forwards the caller clock to the scorer deadline and accepts non-default limits")
    func learnedEntryPointForwardsCallerClockAndAcceptsLimits() async throws {
        try await withSharedCognitionLock {
            let reads = RecipeEstateReadsFake()
            let handle = makeTestHandle()
            // More than targetTokens words, so the compressor must score the block.
            let body = "The reactor commissioning review covered the containment shell, the cooling loop, "
                + "the control room staffing plan, the vendor schedule for the turbine hall, the audit "
                + "findings from the spring inspection, and the budget assumptions for the next two "
                + "fiscal years, with the operator sign-off recorded on the final page."
            let drawer = makeTestDrawer(content: body)
            let id = drawer.id
            await reads.scriptRecallRequest { _, request in
                guard request.queryText == "reactor" else { throw FakeUnscripted(verb: "recall(request)") }
                return makeRecallResult(request: request, hits: [makeRecallHit(drawer)])
            }
            // Non-default bounds. v23 does not read ReferenceExpansionLimits, so this
            // test cannot observe their effect on the output. It checks only that the
            // learned entry point accepts them and that the fallback is the v23 rendering.
            let nonDefault = ReferenceExpansionLimits(maxBytes: 4_096, maxRatio: 3)
            let expected = ContextDistiller(referenceExpansionLimits: nonDefault).distill(
                DistillationInput(original: body),
                converter: .intentSpanV23Attributed, boundedSelection: true).aiText
            // Two distinct clocks. Each run gets a fresh recorder, so requests are not mixed.
            for clock in [t0, Date(timeIntervalSince1970: 1_760_000_000)] {
                let scorer = RecordingRefusingScorer()
                let output = try await DistilledRecall().run(
                    input: .init(query: "reactor", referenceExpansionLimits: nonDefault, now: clock,
                                 compressionStrategy: .learnedPreferred, targetTokens: 4),
                    estate: handle, reads: reads, scorer: scorer)
                let requests = await scorer.requests
                #expect(!requests.isEmpty, "the scorer must be invoked for a body above the target")
                #expect(requests.contains { $0.blockID == id },
                    "the captured drawer must reach the scorer")
                for request in requests {
                    #expect(request.deadline == clock.addingTimeInterval(30),
                        "scorer deadline must be the caller's now plus 30 seconds")
                }
                let match = try #require(output.matches.first { $0.id == id })
                #expect(match.text == expected, "fallback payload is the whole-document v23 rendering")
                let receipt = try #require(output.compressionResults.first { $0.blocks.first?.sourceID == id })
                #expect(receipt.strategyApplied == .deterministic)
            }
        }
    }
}
