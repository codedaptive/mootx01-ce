/// The model seam of a cross-encoder judge: P(true) for one pair, its ids
/// already right-padded with the pad id to the judge's feed length (the
/// smallest of its rungs that holds the pair; `max_tokens` for
/// `cross-encoder-judge-v1`) and its mask 1 for a real token, 0 for padding.
public protocol CrossEncoderPairScorer: Sendable {
    func pTrue(inputIDs: [Int32], attentionMask: [Float]) async throws -> Double
}
