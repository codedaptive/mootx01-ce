import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Encoder placement reporting", .scratchDirectory)
struct EncoderPlacementReportingTests {
    @Test("provider dead reasons follow their inference", arguments: [String?.none, "m: dead since X"])
    func providerDeadReason(reason: String?) {
        let inference = DeadReasonInference(deadReason: reason)
        let encoder = ProviderSpanEncoder(spec: Self.spec, inference: inference)
        let scorer = ProviderPairScorer(profile: .minilmL6, inference: inference)
        #expect(encoder.deadReason == reason)
        #expect(scorer.deadReason == reason)
    }

    @Test("accounting wrappers forward their base's dead reason", arguments: [String?.none, "m: dead since X"])
    func runtimeAccountedDeadReason(reason: String?) {
        let inference = DeadReasonInference(deadReason: reason)
        let lease = RuntimeModelAllocationLease(id: "dead", release: { _ in })
        let encoder = RuntimeAccountedSpanEncoder(
            ProviderSpanEncoder(spec: Self.spec, inference: inference), allocation: lease)
        let scorer = RuntimeAccountedPairScorer(
            ProviderPairScorer(profile: .minilmL6, inference: inference), allocation: lease)
        #expect(encoder.deadReason == reason)
        #expect(scorer.deadReason == reason)
    }

    @Test("the span encoder and its accounting wrapper report the seam's placement and forward the re-attempt")
    func spanEncoderReportsTheSeam() async throws {
        let seam = PlacedInference(.fallback(.gpu, reason: "busy"))
        let encoder = ProviderSpanEncoder(spec: Self.spec, inference: seam)
        let wrapped = RuntimeAccountedSpanEncoder(
            encoder, allocation: RuntimeModelAllocationLease(id: "placed", release: { _ in }))
        #expect(await encoder.computePlacement() == .fallback(.gpu, reason: "busy"))
        #expect(await wrapped.computePlacement() == .fallback(.gpu, reason: "busy"))
        await wrapped.reattemptEngine()
        #expect(seam.reattemptCount == 1)
    }

    @Test("an encoder whose runtime has no unit choice reports none")
    func providerWithoutPlacement() async {
        struct Plain: SpanInference {
            func pooledBatch(_ texts: [String]) async throws -> [[Float]] { [] }
        }
        #expect(await ProviderSpanEncoder(spec: Self.spec, inference: Plain()).computePlacement() == nil)
    }
}
