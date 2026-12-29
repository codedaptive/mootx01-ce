// The strict decoded request of `moot_link_memories`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

public struct AriaV2LinkMemoriesRequest: Sendable {
    public let fromID: UUID
    public let toID: UUID
    public let relationship: String
    public let confidence: String?
    public let evidence: String?
    /// False files an ACTIVE edge — the default, because a caller asked for
    /// this link. True files it `.proposed` instead: the adjudication path,
    /// where the caller judged a borderline candidate and records a reviewable
    /// proposal rather than an immediately-active edge. The user settles it
    /// through moot_review_tunnel.
    public let proposed: Bool
    /// True when the caller sent no `proposed`: the lifecycle is then the server's default, and
    /// the reply reports it.
    public let proposedOmitted: Bool
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "from_id", "to_id", "relationship", "confidence", "evidence", "proposed", "estate_id",
        ])
        fromID = try decoder.requireUUID("from_id")
        toID = try decoder.requireUUID("to_id")
        guard fromID != toID else {
            throw AriaV2InvalidArgument(path: "to_id", message: "from_id and to_id must differ.").jsonRPCError
        }
        relationship = try AriaV2UpdateMemoryRequest.nonEmpty(try decoder.requireString("relationship"), path: "relationship")
        confidence = try decoder.optionalString("confidence")
        evidence = try decoder.optionalString("evidence")
        let sentProposed = try decoder.optionalBoolean("proposed")
        proposedOmitted = sentProposed == nil
        proposed = sentProposed ?? false
        estateID = try decoder.optionalUUID("estate_id")
        try _ = lowerKind()
    }

    func lowerKind() throws -> TunnelKind {
        switch relationship {
        case "relates", "references": return .references
        case "precedes", "blocks": return .blocks
        case "contradicts": return .contradicts
        case "supports", "validates": return .validates
        case "refines", "elaborates": return .elaborates
        case "exemplifies", "covers": return .covers
        case "extends", "derives_from": return .derivesFrom
        case "supersedes": return .supersedes
        case "responds_to": return .respondsTo
        default:
            throw AriaV2InvalidArgument(
                path: "relationship",
                message: "Unsupported relationship '\(AriaV2InvalidArgument.echo(relationship))'.",
                allowed: ["blocks", "contradicts", "covers", "derives_from", "elaborates", "exemplifies", "extends", "precedes", "references", "refines", "relates", "responds_to", "supersedes", "supports", "validates"],
                correction: "use one of the documented relationship values"
            ).jsonRPCError
        }
    }
}
