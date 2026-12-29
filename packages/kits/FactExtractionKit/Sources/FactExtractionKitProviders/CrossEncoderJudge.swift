import FactExtractionKit
import Foundation

/// `cross-encoder-judge-v1` and `-v2`: an NLI sequence classifier scoring the
/// claim (`CrossEncoderJudgeText.claim`) against each premise chunk of the span
/// text (`CrossEncoderJudgeText`, in the package's `CrossEncoderPromptFormat`);
/// the judge's P(true) is the chunks' maximum. Each pair is fed right-padded to
/// the smallest rung that holds it (`CrossEncoderJudgeMath.rung`).
/// Rust twin: `CrossEncoderJudge` in `cross_encoder_judge.rs`.
public actor CrossEncoderJudge: FactJudge {
    private let tokenizer: CrossEncoderTokenizer
    /// The pair scorer.
    private let scorer: any CrossEncoderPairScorer
    private let maxTokens: Int
    private let format: CrossEncoderPromptFormat
    private let rungs: [Int]

    /// A `cross-encoder-judge-v1` judge over `tokenizer` and `scorer` for pairs
    /// of at most `maxTokens` (the package's, which the package keeps in
    /// 1...2047): `cross-encoder-nli-chunkmax-v1`, every pair padded to `maxTokens`.
    public init(tokenizer: CrossEncoderTokenizer, scorer: any CrossEncoderPairScorer, maxTokens: Int) {
        self.init(tokenizer: tokenizer, scorer: scorer, maxTokens: maxTokens, format: .chunkmaxV1, rungs: [maxTokens])
    }

    /// The storage init: the format-and-rungs init (`CrossEncoderJudge+FormatAndRungs.swift`)
    /// delegates to it, and the init above reaches it through that one.
    init(storing tokenizer: CrossEncoderTokenizer, scorer: any CrossEncoderPairScorer, maxTokens: Int,
         format: CrossEncoderPromptFormat, rungs: [Int]) {
        self.tokenizer = tokenizer
        self.scorer = scorer
        self.maxTokens = maxTokens
        self.format = format
        self.rungs = rungs
    }

    /// P(true) for `candidate` on `spanText`: the claim is checked against
    /// `maxTokens` before any chunk is built or scored, then each chunk's pair
    /// is padded to its rung and scored in order.
    ///
    /// - Throws: `FactExtractionError.inferenceFailed` with
    ///   `CrossEncoderJudgeText.lengthRefusal`'s reason for a claim that leaves
    ///   no premise token, or "cross-encoder judge: P(true) is not a
    ///   probability" for a chunk's P(true) that is not finite or lies outside
    ///   [0, 1]; the scorer's errors.
    public func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double {
        let claim = tokenizer.encode(CrossEncoderJudgeText.claim(candidate))
        if let reason = CrossEncoderJudgeText.lengthRefusal(tokens: claim.count + CrossEncoderJudgeText.pairSpecials, maxTokens: maxTokens) {
            throw FactExtractionError.inferenceFailed(reason)
        }
        let chunks = CrossEncoderJudgeText.packChunks(CrossEncoderJudgeText.splitSentences(spanText, format: format),
                                                      size: CrossEncoderJudgeText.chunkTokens, count: { tokenizer.encode($0).count })
        var best = 0.0
        for chunk in chunks {
            let ids = tokenizer.pairIDs(premise: tokenizer.encode(chunk), claim: claim, maxTokens: maxTokens)
            let padding = CrossEncoderJudgeMath.rung(for: ids.count, rungs: rungs) - ids.count
            let p = try await scorer.pTrue(inputIDs: ids + Array(repeating: tokenizer.padID, count: padding),
                                           attentionMask: Array(repeating: 1, count: ids.count) + Array(repeating: 0, count: padding))
            guard p.isFinite, (0...1).contains(p) else {
                throw FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")
            }
            best = max(best, p)
        }
        return best
    }

    /// The on-device verdict: `score`'s confidence. The source's access
    /// posture is not consulted, because nothing leaves the device.
    public func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        .local(confidence: try await score(candidate, spanText: spanText))
    }
}
