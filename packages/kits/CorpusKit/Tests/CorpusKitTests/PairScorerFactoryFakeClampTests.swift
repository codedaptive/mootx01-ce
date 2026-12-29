import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

// MARK: - Clamp branch (fake inference, no model files needed)
@Suite("PairScorerFactory fixedLength clamp (fake inference)", .scratchDirectory)
struct PairScorerFactoryFakeClampTests {

    @Test("fixedLength=128 below maxSequence=512 clamps the scorer's tokenizer maxTokens to 128")
    func clampBranchFakeInference() async throws {
        // Drives `PairScorerFactory.make` with an injectable inference whose
        // fixedLength is 128 (below the profile's maxSequence=512). The factory
        // must detect the clamp and call the seam a second time with a tokenizer
        // whose maxTokens equals the clamped value.
        //
        // Mutation gate: deleting the `effectiveMax < profile.maxSequence` branch
        // causes the seam to be called only once (with maxTokens=512), so the
        // assertion fails with 512 instead of 128.
        //
        // An injected inference may report a compiled ceiling; the Core AI asset
        // is dynamic and reports nil. The clamp is min(profile.maxSequence, fixedLength).
        var lastInference: FakePairInferenceForClamp? = nil
        let scorer = try await PairScorerFactory.make(
            profile: .minilmL6,
            modelDirectory: TestScratch.directory,
            makeInference: { _, tokenizer, _ in
                let inf = FakePairInferenceForClamp(tokenizer: tokenizer)
                lastInference = inf
                return inf
            }
        )
        // 128 < 512, so the clamp branch ran and the seam received a tokenizer
        // with maxTokens=128 on its second call.
        let captured = try #require(lastInference, "makeInference was never called")
        #expect(captured.tokenizer.maxTokens == 128,
            "factory clamp must build a tokenizer with maxTokens=128, got \(captured.tokenizer.maxTokens)")
        // The scorer wraps the clamped inference.
        let ps = try #require(scorer as? ProviderPairScorer, "make must return ProviderPairScorer")
        #expect(ps.inference.fixedLength == 128)
    }

    @Test("the factory hands the requested compute unit to the seam, the engine by default, on every build")
    func factoryPassesTheUnitToTheSeam() async throws {
        final class Units: @unchecked Sendable { var seen: [ComputePlacement.Unit] = [] }
        for requested in ComputePlacement.Unit.allCases {
            let units = Units()
            _ = try await PairScorerFactory.make(
                profile: .minilmL6, modelDirectory: TestScratch.directory, computeUnit: requested,
                makeInference: { _, tokenizer, unit in units.seen.append(unit); return FakePairInferenceForClamp(tokenizer: tokenizer) })
            // The clamp rebuilds once, so the seam is built twice, both times on the requested unit.
            #expect(units.seen == [requested, requested], "\(requested): \(units.seen)")
        }
        let units = Units()
        _ = try await PairScorerFactory.make(
            profile: .minilmL6, modelDirectory: TestScratch.directory,
            makeInference: { _, tokenizer, unit in units.seen.append(unit); return FakePairInferenceForClamp(tokenizer: tokenizer) })
        #expect(units.seen.allSatisfy { $0 == .neuralEngine } && !units.seen.isEmpty)
    }
}
