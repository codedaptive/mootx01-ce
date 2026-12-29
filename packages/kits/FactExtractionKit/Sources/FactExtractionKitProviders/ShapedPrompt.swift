/// The `shapedPrompt` payload of worker protocol 6 (ModelRuntimeKit's
/// `MootAIProtocol`, carried as a `MootAIPayload`): one prompt the Tiny
/// extractor generates for, with its work budget. The keys are the pipe's.
/// Rust twin: `ShapedPromptRequest`.
struct ShapedPrompt: Codable, Equatable, Sendable {
    let prompt: String
    let maximumInputTokens: Int
    let maximumChunks: Int
    let maximumFacts: Int
    let deadlineUnixMilliseconds: Int64?
}
