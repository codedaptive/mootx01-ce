import Foundation

/// The operations only `mootai`, the model worker program, serves
/// (MODELRUNTIMEKIT_SPEC § The model worker program). Requests name a model,
/// never a chip: `mootai` alone places models. Rust twin:
/// `model_runtime_kit::protocol`.
extension MootAIProtocol {
    /// `encode`: `texts` through the span encoder `model` (its model id,
    /// e.g. `arctic-embed-s-w60`), one vector per text, in order.
    public struct EncodeRequest: Codable, Equatable, Sendable {
        public let model: String
        public let textKind: HostedTextKind
        public let texts: [String]

        public init(model: String, textKind: HostedTextKind, texts: [String]) {
            self.model = model
            self.textKind = textKind
            self.texts = texts
        }
    }

    /// The `encode` answer: one unit vector per text, in request order.
    public struct EncodeOutput: Codable, Equatable, Sendable {
        public let vectors: [[Float]]

        public init(vectors: [[Float]]) { self.vectors = vectors }
    }

    /// `score`: each passage paired with `query` through the pair scorer
    /// `model` (e.g. `ms-marco-minilm-l6-cross-v1`).
    public struct ScoreRequest: Codable, Equatable, Sendable {
        public let model: String
        public let query: String
        public let passages: [String]

        public init(model: String, query: String, passages: [String]) {
            self.model = model
            self.query = query
            self.passages = passages
        }
    }

    /// The `score` answer: one logit per passage, in request order.
    public struct ScoreOutput: Codable, Equatable, Sendable {
        public let scores: [Float]

        public init(scores: [Float]) { self.scores = scores }
    }

    /// `health`: no work; the answer carries only `slots` and `loadState`.
    /// Encodes as `{}`.
    public struct HealthRequest: Codable, Equatable, Sendable {
        public init() {}
    }
}
