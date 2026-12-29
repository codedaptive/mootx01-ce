// CommunityContractDispatch+Identity.swift
// The contract-identity tool and its response payload.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Identity

    /// The `moot_community_contract_identity` tool definition.
    ///
    /// Input schema: empty object (no parameters). The tool is called
    /// with `{}` and returns the contract identity fields. The fixture
    /// "identity-exact-match" case specifies `"arguments": {}` and the
    /// result shape.
    var identityTool: ProjectedTool {
        ProjectedTool(
            name: "moot_community_contract_identity",
            description:
                "Returns the identity of the running mootx01 community daemon: " +
                "the contract coordinates, fixture-bundle digest, and the live " +
                "instance and estate UUIDs.",
            inputSchema: .object([
                "type": .string("object"),
                "properties": .object([:]),
                "additionalProperties": .bool(false),
            ]),
            provenance: .community,
            outputSchema: .object([
                "type": .string("object"),
                "properties": .object([
                    "contractID": .object(["type": .string("string")]),
                    "contractVersion": .object(["type": .string("string")]),
                    "fixtureDigestAlgorithm": .object(["type": .string("string")]),
                    "fixtureDigest": .object(["type": .string("string")]),
                    "daemonInstanceID": .object(["type": .string("string")]),
                    "estateID": .object(["type": .string("string")]),
                ]),
                "required": .array([
                    .string("contractID"), .string("contractVersion"),
                    .string("fixtureDigestAlgorithm"), .string("fixtureDigest"),
                    .string("daemonInstanceID"), .string("estateID"),
                ]),
                "additionalProperties": .bool(false),
            ])
        )
    }

    /// Build the `moot_community_contract_identity` response payload.
    ///
    /// UUIDs are wire-encoded as lowercase hyphenated strings (per the
    /// MOOTX01 UUID wire convention: `uuid.uuidString.lowercased()`).
    ///
    /// The `content` wrapper follows the MCP tools/call structured-result
    /// shape: `{"content": [{"type": "text", "text": "<json>"}]}`.
    /// The `structuredContent` field carries the typed result for clients
    /// that parse the outputSchema.
    func contractIdentityResponse() -> JSONValue {
        let identity: [String: JSONValue] = [
            "contractID": .string(CommunityContractConstants.contractID),
            "contractVersion": .string(CommunityContractConstants.contractVersion),
            "fixtureDigestAlgorithm": .string(CommunityContractConstants.fixtureDigestAlgorithm),
            "fixtureDigest": .string(CommunityContractConstants.fixtureDigest),
            // UUIDs as lowercase hyphenated strings — the wire convention for
            // all UUID values in the MOOTX01 MCP surface.
            "daemonInstanceID": .string(state.instanceIdentifier.uuidString.lowercased()),
            "estateID": .string(state.estateIdentifier.uuidString.lowercased()),
        ]
        // Encode as the MCP structured-result shape: a "content" array with one
        // text frame (JSON-serialized identity) and a "structuredContent" field
        // carrying the typed object for schema-aware clients.
        guard let jsonData = try? JSONSerialization.data(
            withJSONObject: jsonObjectFrom(identity),
            options: [.sortedKeys]
        ) else {
            // Unreachable: all values are strings; serialisation cannot fail.
            return .object([:])
        }
        let jsonText = String(decoding: jsonData, as: UTF8.self)
        return .object([
            "content": .array([
                .object([
                    "type": .string("text"),
                    "text": .string(jsonText),
                ])
            ]),
            "structuredContent": .object(identity),
        ])
    }

    /// Convert `[String: JSONValue]` to the `[String: Any]` shape that
    /// JSONSerialization expects. Only string values are needed here.
    private func jsonObjectFrom(_ dict: [String: JSONValue]) -> [String: Any] {
        var result: [String: Any] = [:]
        for (k, v) in dict {
            if case .string(let s) = v { result[k] = s }
        }
        return result
    }
}
