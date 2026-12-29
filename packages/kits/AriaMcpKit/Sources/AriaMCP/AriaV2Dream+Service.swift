import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit
import ServingLib

extension AriaV2Dream {
    /// V2 envelope owner for the unregistered lower lane.  The status in the
    /// result comes exclusively from `Lower`, and authority is revalidated
    /// before a completed or scheduler-owned status leaves the process.
    public struct Service<A: Authority, L: Lower>: Sendable {
        public let authority: A
        public let lower: L

        public init(authority: A, lower: L) {
            self.authority = authority
            self.lower = lower
        }

        public func execute(arguments: JSONValue) async throws -> JSONValue {
            try await execute(try Request(arguments: arguments))
        }

        public func execute(_ request: Request) async throws -> JSONValue {
            let admission: Admission
            switch await authority.admit(requestedEstateID: request.estateID, requestedNow: request.now) {
            case .success(let value): admission = value
            case .failure(.refusal(let r)):
                return AriaV2Envelope.refusal(tool: toolName, error: r)
            case .failure(.invalidArgument(let message)):
                // Semantic range violation on a structurally-valid argument: raise
                // -32602 so destructive paths (pruneRecallTraces, etc.) are never
                // reached with an out-of-range clock.
                throw AriaV2InvalidArgument(
                    path: "now",
                    message: message,
                    correction: "Provide a 'now' no more than 24 hours in the future."
                ).jsonRPCError
            }
            switch await lower.run(admission, request: request) {
            case .failure(.refusal(let r)):
                return AriaV2Envelope.refusal(tool: toolName, error: r)
            case .failure(.invalidArgument(let message)):
                throw AriaV2InvalidArgument(path: "now", message: message).jsonRPCError
            case .success(let outcome):
                switch await authority.revalidate(admission) {
                case .success: return render(outcome, arguments: request.arguments)
                case .failure(.refusal(let r)):
                    return AriaV2Envelope.refusal(tool: toolName, error: r)
                case .failure(.invalidArgument(let message)):
                    throw AriaV2InvalidArgument(path: "now", message: message).jsonRPCError
                }
            }
        }

        /// A completed cycle replies with `AriaV2DreamConfirmation` over its
        /// receipt; any other status is a refusal.
        private func render(_ outcome: SourceOutcome, arguments: JSONValue) -> JSONValue {
            guard let receipt = outcome.receipt else {
                return AriaV2Envelope.refusal(
                    tool: toolName,
                    error: .init(
                        code: "dream_\(outcome.status.rawValue)",
                        message: compactText(for: outcome.status),
                        retryable: outcome.status != .alreadyRunning))
            }
            var data: [String: JSONValue] = [
                "candidatesConsidered": .integer(Int64(receipt.candidatesConsidered)),
                "proposalsEmitted": .array(receipt.proposalsEmitted.map(JSONValue.string)),
                "suppressedDuplicates": .integer(Int64(receipt.suppressedDuplicates)),
                "belowThreshold": .integer(Int64(receipt.belowThreshold)),
                "contradictionsProposed": .integer(Int64(receipt.contradictionsProposed)),
                "contradictionCandidatesBorderline": .integer(Int64(receipt.contradictionCandidatesBorderline)),
                "dreamedTunnelPairs": .array(receipt.dreamedTunnelPairs.map {
                    .object(["sourceDrawerId": .string($0.sourceDrawerID), "targetDrawerId": .string($0.targetDrawerID)])
                }),
            ]
            if let value = receipt.subjectsBackfilled { data["subjectsBackfilled"] = .integer(Int64(value)) }
            if let value = receipt.associationsWritten { data["associationsWritten"] = .integer(Int64(value)) }
            if let value = receipt.associationsNonUniqueProbes { data["associationsNonUniqueProbes"] = .integer(Int64(value)) }
            let confirmation = AriaV2DreamConfirmation.render(arguments: arguments, server: .object(data))
            return AriaV2Envelope.success(
                tool: toolName,
                effect: .write,
                data: confirmation.data,
                meta: ["completeness": .string("incomplete"), "status": .string(outcome.status.rawValue)],
                compactText: confirmation.text)
        }

        private func compactText(for status: SourceStatus) -> String {
            switch status {
            case .completed: "Dreaming cycle completed."
            case .active: "Dreaming cycle is active."
            case .alreadyRunning: "A dreaming cycle is already running."
            case .queued: "Dreaming cycle is queued."
            }
        }
    }
}
