import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

// MARK: - Asset-gated logit test
@Suite("Packaged cross encoder (MOOT_CROSS_ENCODER_ASSETS)", .scratchDirectory)
struct PackagedCrossEncoderTests {

    // The assets are fp16 (the Neural Engine's arithmetic); the export measured
    // a max logit difference of 0.05 against float32 on its fixture, so the
    // bound is 0.1 and the ranking must be the float32 one.
    @Test(
        "the loaded classifier reproduces the float32 reference logits within 0.1 and ranks as it does",
        .enabled(if: PairScorerFactoryTests.packagedAppleDirectory != nil, "MOOT_CROSS_ENCODER_ASSETS not set — skipping asset-gated test")
    )
    func referenceLogits() async throws {
        guard let dir = PairScorerFactoryTests.packagedAppleDirectory else { return }
        // Texts come from the shared fixture: one source of truth for the input strings.
        let fixture = try loadTokenizerParityFixture()
        let scorer = try await PairScorerFactory.make(profile: .minilmL6, modelDirectory: dir)
        // Reference logits from PyTorch FP32, CPU.
        let reference: [(query: String, span: String, logit: Float)] = [
            (fixture.texts["capital"]!, fixture.texts["paris0"]!, 8.089582443237305),
            (fixture.texts["capital"]!, fixture.texts["paris1"]!, -2.3964743614196777),
            (fixture.texts["capital"]!, fixture.texts["berlin"]!, -3.6770708560943604),
            (fixture.texts["boiling"]!, fixture.texts["water"]!, 9.275367736816406),
            (fixture.texts["boiling"]!, fixture.texts["cat"]!, -11.256487846374512),
            (fixture.texts["pet"]!, fixture.texts["cat"]!, 8.426995277404785),
            (fixture.texts["pet"]!, fixture.texts["paris0"]!, -11.166393280029297),
        ]
        for (query, span, expected) in reference {
            let logits = try await scorer.score(query: query, spans: [span])
            #expect(logits.count == 1)
            #expect(abs(logits[0] - expected) < 0.1, "\(query) / \(span): \(logits[0]) vs \(expected)")
        }
        // Batched scoring returns the same values in span order.
        let batch = try await scorer.score(
            query: fixture.texts["capital"]!,
            spans: [fixture.texts["paris0"]!, fixture.texts["paris1"]!, fixture.texts["berlin"]!])
        #expect(batch.count == 3)
        #expect(abs(batch[0] - 8.089582443237305) < 0.1)
        #expect(abs(batch[2] - -3.6770708560943604) < 0.1)
        #expect(batch[0] > batch[1] && batch[1] > batch[2], "the float32 order: paris0, paris1, berlin")
    }

    /// The shared reference vector (`cross_encoder_reference_logits.json`):
    /// conversational pairs and one that truncates at 512 tokens, each
    /// within the fixture's tolerance of float32, every query's pairs in the
    /// float32 order.
    @Test(
        "the loaded classifier reproduces the shared reference vector within its tolerance",
        .enabled(if: PairScorerFactoryTests.packagedAppleDirectory != nil, "MOOT_CROSS_ENCODER_ASSETS not set — skipping asset-gated test")
    )
    func sharedReferenceVector() async throws {
        guard let dir = PairScorerFactoryTests.packagedAppleDirectory else { return }
        let fixture = try loadCrossEncoderReferenceLogits()
        let scorer = try await PairScorerFactory.make(profile: .minilmL6, modelDirectory: dir)
        var byQuery: [String: [(expected: Float, actual: Float)]] = [:]
        for pair in fixture.pairs {
            let logits = try await scorer.score(query: pair.query, spans: [pair.span])
            #expect(logits.count == 1)
            #expect(abs(logits[0] - pair.logit) < fixture.tolerance,
                    "\(pair.query) / \(pair.span.prefix(40)): \(logits[0]) vs \(pair.logit)")
            byQuery[pair.query, default: []].append((pair.logit, logits[0]))
        }
        for (query, scored) in byQuery {
            #expect(scored.sorted { $0.expected > $1.expected }.map(\.actual)
                    == scored.sorted { $0.actual > $1.actual }.map(\.actual), "float32 order for \(query)")
        }
    }
}
