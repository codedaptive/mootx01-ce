import Foundation

extension MootAIProtocol {
    /// One request envelope: the protocol version, the parent's exchange
    /// counter, and exactly one operation's payload. Rust twin:
    /// `model_runtime_kit::protocol::WorkerRequest`.
    public struct Request: Codable, Equatable, Sendable {
        public let protocolVersion: UInt32
        public let requestID: UInt64
        /// The Tiny worker's extraction request, a payload its kit owns.
        public let extraction: MootAIPayload?
        /// The Tiny worker's shaped prompt, a payload its kit owns.
        public let shapedPrompt: MootAIPayload?
        public let classifierLoad: ClassifierLoad?
        public let classify: ClassifierRequest?
        public let generate: GenerateRequest?
        public let classifierUnload: ClassifierUnload?
        /// `mootai` only: a batch of texts through a span encoder.
        public let encode: EncodeRequest?
        /// `mootai` only: passages scored against a query by a pair scorer.
        public let score: ScoreRequest?
        /// `mootai` only: no work, answered with the slots and load states.
        public let health: HealthRequest?

        /// A request of `protocolVersion`, numbered `requestID`, selecting the
        /// operations whose payloads are given.
        public init(protocolVersion: UInt32, requestID: UInt64,
                    extraction: MootAIPayload? = nil, shapedPrompt: MootAIPayload? = nil,
                    classifierLoad: ClassifierLoad? = nil, classify: ClassifierRequest? = nil,
                    generate: GenerateRequest? = nil, classifierUnload: ClassifierUnload? = nil,
                    encode: EncodeRequest? = nil, score: ScoreRequest? = nil, health: HealthRequest? = nil) {
            self.protocolVersion = protocolVersion
            self.requestID = requestID
            self.extraction = extraction
            self.shapedPrompt = shapedPrompt
            self.classifierLoad = classifierLoad
            self.classify = classify
            self.generate = generate
            self.classifierUnload = classifierUnload
            self.encode = encode
            self.score = score
            self.health = health
        }

        /// The number of operations the request selects; a worker serves one.
        public var operationCount: Int {
            [extraction != nil, shapedPrompt != nil, classifierLoad != nil, classify != nil, generate != nil,
             classifierUnload != nil, encode != nil, score != nil, health != nil].filter { $0 }.count
        }

        /// Whether the request selects an operation only `mootai` serves.
        public var isModelOperation: Bool {
            encode != nil || score != nil || health != nil
        }

        /// Whether the request selects a classifier operation.
        public var isClassifierOperation: Bool {
            classifierLoad != nil || classify != nil || generate != nil || classifierUnload != nil
        }

        private enum CodingKeys: String, CodingKey {
            case protocolVersion
            case requestID = "requestId"
            case extraction
            case shapedPrompt
            case classifierLoad
            case classify
            case generate
            case classifierUnload
            case encode
            case score
            case health
        }
    }
}
