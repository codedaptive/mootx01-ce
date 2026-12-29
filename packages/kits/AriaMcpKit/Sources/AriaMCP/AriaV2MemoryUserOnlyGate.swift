import AriaMCPWire
import Foundation
import LocusKit
import ServingLib

// Accepting a memory, confirming one that is still a proposal, and activating
// an edge are the user's decisions, not an agent's: a model that files a
// proposal must not be able to settle it itself. The memory mutations consult
// this gate with their operation context, and the caller is the user only when
// that context carries an `AriaV2TrustedUser`. No caller id, server identity or
// tool input makes a caller the user, so the public lane, which never attaches
// one, is refused every user-only decision. Each refusal names the argument
// only the user may use, and the mutations return it as an `invalid_argument`
// refusal envelope (ARIA_MCP_SPEC §7.3), on the public and first-party lanes
// alike.

enum AriaV2MemoryUserOnlyGate {
    static let acceptMessage = "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."
    static let confirmMessage = "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."
    static let activationMessage = "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'."

    /// The caller is the user exactly when `context` carries an
    /// `AriaV2TrustedUser`; its caller id and server identity play no part.
    /// `moot_review_tunnel` applies the same rule to edge activation and to
    /// routing a reject.
    static func isTrustedUser(_ context: AriaV2MemoryOperationContext) -> Bool {
        context.trustedUser != nil
    }

    /// `propose` files a row pending with trust proposed
    /// (GENIUSLOCUS_ARCHITECTURE_SPEC.md:162). Accepting it keeps the trust
    /// bits, so an accepted row with trust proposed is no longer a proposal.
    static func isProposal(state: LocusKit.State, trust: Trust) -> Bool {
        state == .pending || (trust == .proposed && state != .accepted)
    }

    static func acceptRefusal() -> JSONRPCError {
        AriaV2InvalidArgument(path: "mutation", message: acceptMessage).jsonRPCError
    }

    static func confirmRefusal(path: String) -> JSONRPCError {
        AriaV2InvalidArgument(path: path, message: confirmMessage).jsonRPCError
    }

    static func activationRefusal() -> JSONRPCError {
        AriaV2InvalidArgument(path: "decision", message: activationMessage, allowed: ["endorse", "reject"]).jsonRPCError
    }

    /// The refusal envelope for one of the refusals above: `invalid_argument`,
    /// not retryable, with the invalid-argument object as its `data`.
    static func envelope(tool: String, _ error: JSONRPCError) -> JSONValue {
        AriaV2Envelope.refusal(
            tool: tool,
            error: .init(code: "invalid_argument", message: error.message, retryable: false, data: error.data),
            effect: .write)
    }
}
