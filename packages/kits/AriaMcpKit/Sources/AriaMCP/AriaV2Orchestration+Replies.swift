// AriaV2Orchestration+Replies.swift — the orchestration estate check and reply envelopes.

import AriaMCPWire
import Foundation
import ServingLib

extension AriaV2Orchestration {
    /// A lower failure on a typed orchestration operation is the operational
    /// refusal `orchestration_unavailable`: a synthesis the lower cannot
    /// complete, an empty migration plan, an unknown, disqualified or terminal
    /// winner branch, or a federated recall with no authorized peer all answer
    /// with this one code and fixed message.
    /// The lower's own error description never reaches the wire, so the caller
    /// cannot read estate structure out of a refusal. `retryable` is true
    /// because the same call can succeed once the estate changes (a peer is
    /// granted, a plan is supplied). One exception: a `moot_migration_confirm`
    /// refusal of a listed discard id (`migrationConfirmationRefused`) carries
    /// CognitionKit's action text with `retryable` false, because the same call
    /// cannot pass. That refusal is rendered in `confirmMigration`, not by this
    /// function. The text names only branch ids the caller supplied itself and
    /// their status, so it reveals nothing the caller did not name. A thrown
    /// `JSONRPCError` is a syntax fault the caller can fix and is rethrown for
    /// the dispatcher to answer as `invalid_argument`.
    func orchestrationUnavailable(_ operation: AriaV2OrchestrationOperation) -> JSONValue {
        AriaV2Envelope.refusal(tool: operation.rawValue, error: .init(
            code: "orchestration_unavailable",
            message: "The selected typed orchestration operation is unavailable.",
            retryable: true))
    }

    func validate(_ estateID: UUID?) throws {
        guard estateID == nil || estateID == context.estateID else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "The requested estate is not available to this caller.")
        }
    }

    /// A read's reply, whose text names the selected estate.
    func response(_ operation: AriaV2OrchestrationOperation, data: JSONValue) -> JSONValue {
        response(operation, data: data,
                 text: "\(operation.rawValue) completed for selected estate \(context.estateID.uuidString.lowercased()).")
    }

    func response(_ operation: AriaV2OrchestrationOperation, data: JSONValue, text: String) -> JSONValue {
        AriaV2Envelope.success(
            tool: operation.rawValue, effect: operation.effect, data: data,
            meta: [
                "completeness": .string("incomplete"),
                "server_identity": .string(context.serverIdentity),
                "session_id": .string(context.sessionID),
                "observed_at": .string(ISO8601DateFormatter().string(from: context.now())),
            ],
            compactText: text)
    }
}
