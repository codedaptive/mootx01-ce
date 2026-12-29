import Foundation

extension MootAIProtocol {
    /// One response envelope: the request's number echoed, and its answer or
    /// failure. An absent field is omitted, never written as null. Rust twin:
    /// `model_runtime_kit::protocol::WorkerResponse`.
    public struct Response: Codable, Equatable, Sendable {
        public let protocolVersion: UInt32
        public let requestID: UInt64
        /// The Tiny worker's extraction answer, a payload its kit owns.
        public let result: MootAIPayload?
        /// A raw generation's text.
        public let rawOutput: String?
        /// The failure's text.
        public let error: String?
        /// The failure's wire code (`waiting`, `modelOff`, `noSlot`, ...).
        public var errorCode: String?
        /// A `classify` answer.
        public var classification: ClassifierOutput?
        /// A `generate` answer.
        public var generation: GenerationOutput?
        /// The package a `classifierLoad` or `classifierUnload` acted on.
        public var acknowledgedPackageID: String?
        /// A classifier backend's `RuntimeFailure`, by case name
        /// (`runtimeFailureName`), beside `error`'s text; `resourceDenied`
        /// for a `ModelEngineRefusal`.
        public var runtimeFailure: String?
        /// The compute-ladder placements the child recorded since its last
        /// response (`ModelPlacements.takeUnsent`), absent when none: how a
        /// load made in the child reaches the parent's diagnostics.
        public var placements: [ModelPlacement]?
        /// An `encode` answer (`mootai`).
        public var encoding: EncodeOutput?
        /// A `score` answer (`mootai`).
        public var scoring: ScoreOutput?
        /// Free slots per chip after this answer; `mootai` sets it on every
        /// answer and the daemon sends exactly that many next requests.
        public var slots: ChipSlotCount?
        /// The load state of every model `mootai` was asked to run; `mootai`
        /// sets it on every answer.
        public var loadState: [ModelLoadStatus]?

        /// A response to `requestID` with no answer fields beyond these set.
        public init(protocolVersion: UInt32, requestID: UInt64, result: MootAIPayload?, rawOutput: String?,
                    error: String?) {
            self.protocolVersion = protocolVersion
            self.requestID = requestID
            self.result = result
            self.rawOutput = rawOutput
            self.error = error
        }

        private enum CodingKeys: String, CodingKey {
            case protocolVersion
            case requestID = "requestId"
            case result
            case rawOutput
            case error
            case errorCode
            case classification
            case generation
            case acknowledgedPackageID = "acknowledgedPackageId"
            case runtimeFailure
            case placements
            case encoding
            case scoring
            case slots
            case loadState
        }

        /// This response with the placements `record` holds unsent, taken
        /// from it; unchanged when it holds none. A worker child sends every
        /// response through this.
        public func carryingPlacements(from record: ModelPlacements) -> Response {
            let unsent = record.takeUnsent()
            guard !unsent.isEmpty else { return self }
            var response = self
            response.placements = unsent
            return response
        }

        /// A raw generation's answer, `output`.
        public static func rawSuccess(requestID: UInt64, output: String) -> Response {
            Response(protocolVersion: version, requestID: requestID, result: nil, rawOutput: output, error: nil)
        }

        /// A failure answer: `error`'s text, and its wire code when it has one.
        public static func failure(requestID: UInt64, error: String, errorCode: String? = nil) -> Response {
            var response = Response(protocolVersion: version, requestID: requestID, result: nil, rawOutput: nil,
                                    error: error)
            response.errorCode = errorCode
            return response
        }

        /// An acknowledgement of a load or unload of `packageID`.
        public static func acknowledgement(requestID: UInt64, packageID: String) -> Response {
            var response = Response(protocolVersion: version, requestID: requestID, result: nil, rawOutput: nil,
                                    error: nil)
            response.acknowledgedPackageID = packageID
            return response
        }

        public static func classifierFailure(requestID: UInt64, _ error: any Error) -> Response {
            guard let classed = RuntimeFailure.classed(error) else {
                return .failure(requestID: requestID, error: String(describing: error),
                                errorCode: (error as? any MootAIWireCoded)?.wireCode)
            }
            var response = Response.failure(requestID: requestID, error: String(describing: error))
            response.runtimeFailure = runtimeFailureName(classed)
            return response
        }
    }
}
