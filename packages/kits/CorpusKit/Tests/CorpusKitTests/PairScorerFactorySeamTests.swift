import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

// MARK: - Asset-gated seam test
/// The packaged embed and encode assets load through the Core AI seam, whose
/// longest entrypoint is the profile's 512: no tighter compiled length, so the
/// tokenizer's `maxTokens` is the profile's `maxSequence` unclamped. It loads
/// with the Neural Engine preferred and reports that placement.
@Suite("PairScorerFactory packaged seam (MOOT_CROSS_ENCODER_ASSETS)", .scratchDirectory)
struct PairScorerFactorySeamTests {

    @Test(
        "the packaged classifier loads through CoreAIPairInference with no fixed length",
        .enabled(if: PairScorerFactoryTests.packagedAppleDirectory != nil, "MOOT_CROSS_ENCODER_ASSETS not set — skipping asset-gated test")
    )
    func seamIsCoreAI() async throws {
        guard let dir = PairScorerFactoryTests.packagedAppleDirectory else { return }
        let scorer = try await PairScorerFactory.make(profile: .minilmL6, modelDirectory: dir)
        let ps = try #require(scorer as? ProviderPairScorer, "factory must return ProviderPairScorer")
        let seam = try #require(ps.inference as? CoreAIPairInference, "inference is not CoreAIPairInference")
        #expect(seam.fixedLength == nil)
        #expect(seam.backend == "coreai")
        #expect(seam.tokenizer.maxTokens == CrossEncoderProfile.minilmL6.maxSequence)
        let placement = await scorer.computePlacement()
        #expect(placement == .neuralEngine, "placement: \(String(describing: placement))")
        // An operator's GPU choice loads on the GPU, through the same seam, and is reported as requested.
        let gpu = try await PairScorerFactory.make(profile: .minilmL6, modelDirectory: dir, computeUnit: .gpu)
        #expect(await gpu.computePlacement() == .on(.gpu))
    }
}
