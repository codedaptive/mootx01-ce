/// A cross-encoder judge's `prompt_format`, its raw value the format id. The
/// two formats render the same pair (the claim as hypothesis, the span text in
/// premise chunks of up to 400 tokens, the maximum over chunks) and differ only
/// in how the span text is cut into sentences
/// (`CrossEncoderJudgeText.splitSentences(_:format:)`). Which one a package
/// must carry is fixed by its architecture and runtime (`FactJudgePackage`).
/// Rust twin: `CrossEncoderPromptFormat`.
public enum CrossEncoderPromptFormat: String, Sendable, Equatable, CaseIterable {
    /// Sentences end after `.`, `!` or `?` followed by white space.
    case chunkmaxV1 = "cross-encoder-nli-chunkmax-v1"
    /// As v1, and also after `。`, `！`, `？` and `；` with or without white space.
    case chunkmaxV2 = "cross-encoder-nli-chunkmax-v2"
}
