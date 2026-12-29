// Learned evidence compression: fallbacks, provider failures, protection and the native profile. Fixtures: TestSupport+Compression*.swift.

import Foundation
import Testing
@testable import ContextDistillLib

@Test func nativeInstalledProfileCompressionKeepsTheReceipt() async {
    let source = "The patient should not take more than 25 mg before breakfast. Alice may prefer tea.\nWill the dose stay below 30 mg?"
    let block = AttributedEvidenceBlock(sourceID: "native-fixture", sourceRevision: "1", text: source, attribution: "test")
    let result = await LearnedEvidenceCompressor.compress(
        .init(blocks: [block], strategy: .learnedPreferred, targetTokens: 11,
              tokenizerBudgetID: "cl100k_base", workLimit: 16384),
        scorer: NativeProfileScorer(), now: compressionTestNow,
        deterministic: { _ in AttributedEvidenceBlock(sourceID: "native-fixture", sourceRevision: "1", text: "FALLBACK", attribution: "test") })
    #expect(result.status == .compressed)
    #expect(result.reason == nil)
    #expect(result.strategyApplied == .learnedPreferred)
    #expect(result.providerIdentity == "test-native-profile")
    #expect(result.tokenizerBudgetID == "cl100k_base")
    #expect(result.requestedTokens == 11)
    #expect(result.actualTokens == 11)
    let spans = whitespaceTokenSpans(source)
    let expectedSpans = [2, 3, 5, 6, 7, 9, 12, 13, 19, 20, 21].map { spans[$0] }
    #expect(result.blocks == [AttributedEvidenceBlock(
        sourceID: "native-fixture", sourceRevision: "1",
        text: "should not more than 25 before may prefer below 30 mg?",
        originalSpans: expectedSpans, attribution: "test", protectedSpans: [])])
    #expect(result.retainedOriginalSpans == ["native-fixture": expectedSpans])
}

@Suite("Learned evidence compression")
struct LearnedEvidenceCompressionTests {

    @Test func deterministicStrategyPreservesTheExistingContextDistillerOutput() async throws {
        let value = try fixture()
        let block = try evidenceBlock(value)
        let baseline = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)).distill(.init(original: block.text), converter: .intentSpanV23Attributed)
        let result = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .deterministic, targetTokens: 100), scorer: nil, now: compressionTestNow,
            deterministic: deterministicBlock)
        #expect(result.strategyApplied == .deterministic)
        #expect(result.blocks.first?.text == baseline.aiText)
        #expect(result.tokenizerBudgetID == "whitespace-test-v1")
        #expect(result.status == .compressed)
    }

    @Test func learnedPreferredFailureUsesTheInjectedDeterministicFallback() async throws {
        let block = try evidenceBlock(fixture())
        let fallback = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 5),
            scorer: FixtureTokenScorer(behavior: .failure), now: compressionTestNow, deterministic: markedDeterministicBlock)
        #expect(fallback.strategyApplied == .deterministic)
        #expect(fallback.blocks.first?.text == "deterministic fallback")
        #expect(fallback.status == .compressed)
        #expect(fallback.reason?.contains("provider failed") == true)
    }

    @Test func learnedProviderFailureReasonHasFixedPrefix() async throws {
        let block = try evidenceBlock(fixture())
        let fallback = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 5),
            scorer: FixtureTokenScorer(behavior: .failure), now: compressionTestNow, deterministic: markedDeterministicBlock)
        expectFixedReasonPrefix(fallback.reason)
    }

    /// Fallback site: the native scoreLLMLingua call throws (the catch in compress).
    @Test func learnedNativeFailureReasonHasFixedPrefix() async throws {
        let block = try evidenceBlock(fixture())
        let fallback = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 5),
            scorer: FixtureTokenScorer(behavior: .nativeFailure), now: compressionTestNow, deterministic: markedDeterministicBlock)
        expectFixedReasonPrefix(fallback.reason)
    }

    /// Fallback site: LLMLinguaSelection.project rejects the native result (the same catch).
    @Test func learnedNativeProjectionFailureReasonHasFixedPrefix() async throws {
        let block = try evidenceBlock(fixture())
        let fallback = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 5),
            scorer: FixtureTokenScorer(behavior: .nativeProjectionFailure), now: compressionTestNow, deterministic: markedDeterministicBlock)
        expectFixedReasonPrefix(fallback.reason)
    }

    @Test func requiredModeCannotSilentlyUseTheDeterministicCallback() async throws {
        let block = try evidenceBlock(fixture())
        let required = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedRequired, targetTokens: 5), scorer: nil, now: compressionTestNow,
            deterministic: markedDeterministicBlock)
        #expect(required.status == .unavailable)
        #expect(required.strategyApplied == .learnedRequired)
        #expect(required.blocks.first?.text == block.text)
        #expect(required.blocks.first?.text != "deterministic fallback")
    }

    @Test func completeSourceFailurePolicyReturnsExactOriginalWhitespace() async throws {
        let block = try evidenceBlock(fixture())
        for behavior in [ScorerBehavior.failure, .nonFiniteScore] {
            let result = await LearnedEvidenceCompressor.compress(
                request(block, strategy: .learnedPreferred, targetTokens: 2,
                    preservation: .completeSourceOnFailure),
                scorer: FixtureTokenScorer(behavior: behavior), now: compressionTestNow, deterministic: markedDeterministicBlock)
            #expect(result.status == .compressionSkipped)
            #expect(result.strategyApplied == .deterministic)
            #expect(result.blocks.first?.text.utf8.elementsEqual(block.text.utf8) == true)
            #expect(result.blocks.first?.text.hasSuffix("   \n") == true)
            #expect(result.blocks.first?.text != "deterministic fallback")
        }
    }

    @Test func duplicateIndicesAndInvalidScoresAreRejectedBeforeRetention() async throws {
        let block = try evidenceBlock(fixture())
        for behavior in [ScorerBehavior.duplicateIndex, .nonFiniteScore] {
            let result = await LearnedEvidenceCompressor.compress(
                request(block, strategy: .learnedPreferred, targetTokens: 5),
                scorer: FixtureTokenScorer(behavior: behavior), now: compressionTestNow, deterministic: markedDeterministicBlock)
            #expect(result.strategyApplied == .deterministic)
            #expect(result.blocks.first?.text == "deterministic fallback")
            #expect(result.reason?.contains("invalid token-score") == true)
        }
    }

    @Test func protectedEvidenceSurvivesWithSourceScalarByteAndWordAlignment() async throws {
        let value = try fixture()
        let block = try evidenceBlock(value)
        let result = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 11),
            scorer: FixtureTokenScorer(behavior: .protectedTokens), now: compressionTestNow, deterministic: deterministicBlock)
        let rendered = try #require(result.blocks.first)
        #expect(result.status == .compressed)
        #expect(result.actualTokens <= result.requestedTokens)
        #expect(rendered.attribution == value.attribution)
        for protected in value.protectedText { #expect(rendered.text.contains(protected)) }
        #expect(whitespaceTokenSpans(rendered.text).count < whitespaceTokenSpans(block.text).count)

        let retained = try #require(result.retainedOriginalSpans[value.sourceID])
        for span in retained {
            #expect(span.startUTF8Byte == utf8Offset(in: block.text, scalarOffset: span.startScalar))
            #expect(span.endUTF8Byte == utf8Offset(in: block.text, scalarOffset: span.endScalar))
        }
        let zoe = try #require(span(block.text, matching: "Zoë"))
        #expect(zoe.startScalar == 0 && zoe.endScalar == 3)
        #expect(zoe.startUTF8Byte == 0 && zoe.endUTF8Byte == 4)
        #expect(retained.contains(zoe))
    }

    @Test func sourceConsumerDerivesProtectionWithoutInjectedFixtureSpans() async throws {
        let value = try fixture()
        let block = AttributedEvidenceBlock(sourceID: value.sourceID, sourceRevision: value.sourceRevision,
            text: value.text, attribution: value.attribution,
            protectedSpans: LearnedEvidenceCompressor.sourceProtectionSpans(value.text))
        let result = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 10),
            scorer: FixtureTokenScorer(behavior: .protectedTokens), now: compressionTestNow, deterministic: deterministicBlock)
        let text = try #require(result.blocks.first?.text)
        for protected in value.protectedText { #expect(text.contains(protected)) }
        #expect(result.actualTokens == whitespaceTokenSpans(text).count)
        #expect(result.status == .budgetUnmet || result.actualTokens <= result.requestedTokens)
        let refused = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedRequired, targetTokens: 10, preservation: .completeSourceOnFailure),
            scorer: nil, now: compressionTestNow, deterministic: deterministicBlock)
        #expect(refused.status == .unavailable)
    }

    @Test func protectedContentBudgetOverflowIsReportedWithoutDroppingEvidence() async throws {
        let value = try fixture()
        let block = try evidenceBlock(value)
        let result = await LearnedEvidenceCompressor.compress(
            request(block, strategy: .learnedPreferred, targetTokens: 1),
            scorer: FixtureTokenScorer(behavior: .protectedTokens), now: compressionTestNow, deterministic: deterministicBlock)
        #expect(result.status == .budgetUnmet)
        #expect(result.requestedTokens == 1)
        #expect(result.actualTokens > result.requestedTokens)
        let rendered = try #require(result.blocks.first?.text)
        for protected in value.protectedText { #expect(rendered.contains(protected)) }
        #expect(rendered.contains("not"))
    }
}
