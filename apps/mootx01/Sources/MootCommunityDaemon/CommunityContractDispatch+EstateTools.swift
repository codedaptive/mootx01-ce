// CommunityContractDispatch+EstateTools.swift
// The estate-lifecycle tool schemas and their shared schema builders.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Estate tool list

    var estateTools: [ProjectedTool] {
        [
            makeEstateTool(
                name: "moot_community_estate_inspect",
                description: "Returns the current estate lifecycle state. Read-only — never mutates the estate.",
                inputSchema: emptySchema()
            ),
            makeEstateTool(
                name: "moot_community_estate_create",
                description: "Creates a new estate. Permitted only when inspect returns needsCreation.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["name": .object(["type": .string("string")])]),
                    "required": .array([.string("name")]),
                    "additionalProperties": .bool(false),
                ])
            ),
            makeEstateTool(
                name: "moot_community_estate_open",
                description: "Opens an existing estate by its UUID.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["estateID": .object(["type": .string("string")])]),
                    "required": .array([.string("estateID")]),
                    "additionalProperties": .bool(false),
                ])
            ),
            makeEstateTool(
                name: "moot_community_estate_migrate",
                description: "Starts or reports a migration operation for the given plan.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["planID": .object(["type": .string("string")])]),
                    "required": .array([.string("planID")]),
                    "additionalProperties": .bool(false),
                ])
            ),
            makeEstateTool(
                name: "moot_community_estate_recover",
                description: "Applies a recovery choice to an estate in a recoverable state.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["choiceID": .object(["type": .string("string")])]),
                    "required": .array([.string("choiceID")]),
                    "additionalProperties": .bool(false),
                ])
            ),
            makeEstateTool(
                name: "moot_community_estate_cancel",
                description: "Cancels the current lifecycle operation.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["operationID": .object(["type": .string("string")])]),
                    "required": .array([.string("operationID")]),
                    "additionalProperties": .bool(false),
                ])
            ),
        ]
    }

    private func makeEstateTool(name: String, description: String, inputSchema: JSONValue) -> ProjectedTool {
        ProjectedTool(
            name: name,
            description: description,
            inputSchema: inputSchema,
            provenance: .community,
            outputSchema: estateLifecycleStateOutputSchema()
        )
    }

    func emptySchema() -> JSONValue {
        .object([
            "type": .string("object"),
            "properties": .object([:]),
            "additionalProperties": .bool(false),
        ])
    }

    /// Minimal output schema for EstateLifecycleState (the discriminated union
    /// shape from the contract). Clients use structuredContent for typed access;
    /// this schema documents the discriminator field.
    private func estateLifecycleStateOutputSchema() -> JSONValue {
        .object([
            "type": .string("object"),
            "properties": .object([
                "state": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("state")]),
        ])
    }
}
