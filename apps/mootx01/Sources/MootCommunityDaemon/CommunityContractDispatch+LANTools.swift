// CommunityContractDispatch+LANTools.swift
// The five LAN-family tool schemas.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - LAN tool schemas (CORE-08)

    /// The five LAN-family tool schemas.
    ///
    /// Gated: accessed only when `lan != nil` (communityToolList gate).
    var lanTools: [ProjectedTool] {
        let outcomeSchema: JSONValue = .object([
            "type": .string("object"),
            "properties": .object(["outcome": .object(["type": .string("string")])]),
            "required": .array([.string("outcome")]),
        ])
        let stateSchema: JSONValue = .object([
            "type": .string("object"),
            "properties": .object(["state": .object(["type": .string("string")])]),
            "required": .array([.string("state")]),
        ])
        return [
            ProjectedTool(
                name: "moot_community_lan_status",
                description: "Returns the current LAN serving state: stopped, starting, active{endpoint,authentication}, interrupted{reason}, blocked{reason}, or failed{reason}. Read-only.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: stateSchema
            ),
            ProjectedTool(
                name: "moot_community_lan_policy",
                description: "Returns eligibility counts (eligible/ineligible) and the policy description. Counts are computed live from the capture ledger. Read-only.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "eligibleCount":     .object(["type": .string("integer")]),
                        "ineligibleCount":   .object(["type": .string("integer")]),
                        "policyDescription": .object(["type": .string("string")]),
                    ]),
                    "required": .array([
                        .string("eligibleCount"),
                        .string("ineligibleCount"),
                        .string("policyDescription"),
                    ]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_lan_start",
                description: "Start LAN serving. Returns started{endpoint,authentication} on success, denied{lan-authority-missing} when authority is absent, or failed{reason} on error.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_lan_stop",
                description: "Stop LAN serving and close the socket. Returns stopped when the endpoint is no longer serving, or failed{reason} on error.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_lan_refresh_eligibility",
                description: "Recompute LAN eligibility from the current capture ledger. Takes effect on the live server without restart. Returns updated{eligibleCount,ineligibleCount}, refused{reason}, or failed{reason}.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: outcomeSchema
            ),
        ]
    }
}
