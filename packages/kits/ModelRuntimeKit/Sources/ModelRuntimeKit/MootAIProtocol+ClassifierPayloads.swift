// Its own file: the eight classifier payloads are one wire table (MODELRUNTIMEKIT_SPEC § The mootai wire),
// kept together so their keys read against it in one place.
import Foundation

/// The classifier operations (`classifierLoad`, `classify`, `generate`,
/// `classifierUnload`) and their answers. Rust twin: `model_runtime_kit::protocol`.
extension MootAIProtocol {
    /// `classifierLoad`: load one package in the child. The descriptor is the
    /// one the parent's manager admitted; a judge also names the library
    /// digest its package was validated against.
    public struct ClassifierLoad: Codable, Equatable, Sendable {
        public let descriptor: ModelPackageDescriptor
        public let judgeTemplateSHA256: String?

        public init(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?) {
            self.descriptor = descriptor
            self.judgeTemplateSHA256 = judgeTemplateSHA256
        }

        private enum CodingKeys: String, CodingKey {
            case descriptor
            case judgeTemplateSHA256 = "judgeTemplateSha256"
        }
    }

    /// One label of a `classify` request.
    public struct ClassifierLabel: Codable, Equatable, Sendable {
        public let id: String
        public let text: String

        public init(id: String, text: String) {
            self.id = id
            self.text = text
        }
    }

    /// `classify`: one `ClassificationRequest` for a loaded package. The
    /// runtime's request UUID stays in the parent, which builds the answer's
    /// `RuntimeClassification` with it; the deadline crosses as Unix
    /// milliseconds.
    public struct ClassifierRequest: Codable, Equatable, Sendable {
        public let packageID: String
        public let text: String
        public let labels: [ClassifierLabel]
        public let multiLabel: Bool
        public let taskRecipe: String
        public let limit: Int
        public let deadlineUnixMilliseconds: Int64

        public init(packageID: String, text: String, labels: [ClassifierLabel], multiLabel: Bool,
                    taskRecipe: String, limit: Int, deadlineUnixMilliseconds: Int64) {
            self.packageID = packageID
            self.text = text
            self.labels = labels
            self.multiLabel = multiLabel
            self.taskRecipe = taskRecipe
            self.limit = limit
            self.deadlineUnixMilliseconds = deadlineUnixMilliseconds
        }

        private enum CodingKeys: String, CodingKey {
            case packageID = "packageId"
            case text, labels, multiLabel, taskRecipe, limit, deadlineUnixMilliseconds
        }
    }

    /// `classifierUnload`: drop one package from the child.
    public struct ClassifierUnload: Codable, Equatable, Sendable {
        public let packageID: String

        public init(packageID: String) { self.packageID = packageID }

        private enum CodingKeys: String, CodingKey { case packageID = "packageId" }
    }

    /// `generate`: one structured generation for a loaded package (LLMLingua's
    /// token scores). The runtime's request UUID stays in the parent, as for
    /// `classify`. The rendered input crosses as UTF-8 text, not bytes: every
    /// producer renders JSON, and a parent refuses input that is not UTF-8
    /// (`inferenceFailed`) before sending it.
    public struct GenerateRequest: Codable, Equatable, Sendable {
        public let packageID: String
        public let renderedInput: String
        public let maximumOutputTokens: Int
        public let deadlineUnixMilliseconds: Int64

        public init(packageID: String, renderedInput: String, maximumOutputTokens: Int,
                    deadlineUnixMilliseconds: Int64) {
            self.packageID = packageID
            self.renderedInput = renderedInput
            self.maximumOutputTokens = maximumOutputTokens
            self.deadlineUnixMilliseconds = deadlineUnixMilliseconds
        }

        private enum CodingKeys: String, CodingKey {
            case packageID = "packageId"
            case renderedInput, maximumOutputTokens, deadlineUnixMilliseconds
        }
    }

    /// A `generate` answer: the backend's `RuntimeGeneration`, its bytes as
    /// UTF-8 text (a child refuses output that is not UTF-8 as
    /// `malformedOutput`). An absent token count is omitted.
    public struct GenerationOutput: Codable, Equatable, Sendable {
        public let text: String
        public let stopReason: String
        public let inputTokens: Int?
        public let outputTokens: Int?

        public init(text: String, stopReason: String, inputTokens: Int?, outputTokens: Int?) {
            self.text = text
            self.stopReason = stopReason
            self.inputTokens = inputTokens
            self.outputTokens = outputTokens
        }
    }

    /// One score of a `classification` answer.
    public struct ClassifierScore: Codable, Equatable, Sendable {
        public let labelID: String
        public let value: Double

        public init(labelID: String, value: Double) {
            self.labelID = labelID
            self.value = value
        }

        private enum CodingKeys: String, CodingKey {
            case labelID = "labelId"
            case value
        }
    }

    /// A `classify` answer: the backend's `RuntimeClassification` without its
    /// request UUID.
    public struct ClassifierOutput: Codable, Equatable, Sendable {
        public let scores: [ClassifierScore]
        public let coveredLabels: Int
        public let truncated: Bool

        public init(scores: [ClassifierScore], coveredLabels: Int, truncated: Bool) {
            self.scores = scores
            self.coveredLabels = coveredLabels
            self.truncated = truncated
        }
    }
}
