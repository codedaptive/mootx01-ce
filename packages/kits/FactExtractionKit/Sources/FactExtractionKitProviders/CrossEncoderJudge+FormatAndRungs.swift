extension CrossEncoderJudge {
    /// A judge rendering `format`, each pair padded to the smallest of `rungs`
    /// (ascending, the last `maxTokens`, as `CrossEncoderV2Manifest` checks a
    /// package's) that holds it.
    public init(tokenizer: CrossEncoderTokenizer, scorer: any CrossEncoderPairScorer, maxTokens: Int,
                format: CrossEncoderPromptFormat, rungs: [Int]) {
        self.init(storing: tokenizer, scorer: scorer, maxTokens: maxTokens, format: format, rungs: rungs)
    }
}
