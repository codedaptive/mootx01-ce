// The strict decoded request of `moot_review_tunnel`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

public struct AriaV2ReviewTunnelRequest: Sendable {
    public enum Decision: String, Sendable {
        case accept
        case reject
        case endorse
    }

    /// The user's spelling in the review audit: the reviewer id the trusted
    /// first-party session records (`FirstPartyProviderCallContext.reviewContext`).
    /// It names the user in audit rows only; whether a reviewer is the user is
    /// decided by `AriaV2MemoryUserOnlyGate.isTrustedUser`, never by this string.
    public static let userReviewer = "user"

    public let tunnelID: UUID
    public let decision: Decision
    public let note: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["tunnel_id", "decision", "note", "estate_id"])
        tunnelID = try decoder.requireUUID("tunnel_id")
        let rawDecision = try decoder.requireString("decision")
        guard let decision = Decision(rawValue: rawDecision) else {
            throw AriaV2InvalidArgument(path: "decision", message: "Unsupported review decision '\(AriaV2InvalidArgument.echo(rawDecision))'.", allowed: Decision.all).jsonRPCError
        }
        self.decision = decision
        note = try decoder.optionalString("note")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
