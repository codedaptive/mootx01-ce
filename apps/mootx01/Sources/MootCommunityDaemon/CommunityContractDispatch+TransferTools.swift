// CommunityContractDispatch+TransferTools.swift
// The nine transfer-family tool schemas.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Transfer tool schemas (CORE-07)

    /// The nine transfer-family tool schemas.
    ///
    /// Gated: this var is accessed only when `transfer != nil` (communityToolList
    /// gate). The schemas document the byte-exact argument shapes from contract.json.
    var transferTools: [ProjectedTool] {
        let bookmarkAndDisplayName: JSONValue = .object([
            "type": .string("object"),
            "properties": .object([
                "bookmark":    .object(["type": .string("string")]),
                "displayName": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("bookmark"), .string("displayName")]),
            "additionalProperties": .bool(false),
        ])
        let bookmarkOnly: JSONValue = .object([
            "type": .string("object"),
            "properties": .object([
                "bookmark": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("bookmark")]),
            "additionalProperties": .bool(false),
        ])
        let planTokenOnly: JSONValue = .object([
            "type": .string("object"),
            "properties": .object([
                "planToken": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("planToken")]),
            "additionalProperties": .bool(false),
        ])
        let jobIDOnly: JSONValue = .object([
            "type": .string("object"),
            "properties": .object([
                "jobID": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("jobID")]),
            "additionalProperties": .bool(false),
        ])
        let bookmarkFileNameScope: JSONValue = .object([
            "type": .string("object"),
            "properties": .object([
                "bookmark":   .object(["type": .string("string")]),
                "fileName":   .object(["type": .string("string")]),
                "scopeToken": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("bookmark"), .string("fileName"), .string("scopeToken")]),
            "additionalProperties": .bool(false),
        ])
        let bookmarkFileName: JSONValue = .object([
            "type": .string("object"),
            "properties": .object([
                "bookmark": .object(["type": .string("string")]),
                "fileName": .object(["type": .string("string")]),
            ]),
            "required": .array([.string("bookmark"), .string("fileName")]),
            "additionalProperties": .bool(false),
        ])
        let outcomeSchema: JSONValue = .object([
            "type": .string("object"),
            "properties": .object(["outcome": .object(["type": .string("string")])]),
            "required": .array([.string("outcome")]),
        ])
        return [
            ProjectedTool(
                name: "moot_community_transfer_import_source",
                description: "Validate an import source file bookmark and detect its transfer format. Read-only. Returns selected{format} or denied{reason}.",
                inputSchema: bookmarkAndDisplayName,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_import_plan",
                description: "Plan an import without mutating the estate. Classifies records as recognized, duplicate, or invalid. Returns planned{plan} or failed{reason}.",
                inputSchema: bookmarkOnly,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_import_execute",
                description: "Execute an import job bound to a prior plan token. Exact planToken retry returns the existing jobID (idempotent). Returns submitted{jobID}, denied{reason}, or failed{reason}.",
                inputSchema: planTokenOnly,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_export_destination",
                description: "Validate an export destination bookmark. Returns selected or denied{reason}.",
                inputSchema: bookmarkFileName,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_export_scopes",
                description: "Return available export scopes with real candidate counts from the current estate. Read-only.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["scopes": .object(["type": .string("array")])]),
                    "required": .array([.string("scopes")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_transfer_export_plan",
                description: "Plan an export without writing the final output file. Read-only — zero estate mutation. Returns planned{plan} or failed{reason}.",
                inputSchema: bookmarkFileNameScope,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_export_execute",
                description: "Execute an export job bound to a prior plan token. Exact planToken retry returns the existing jobID (idempotent). Returns submitted{jobID}, denied{reason}, or failed{reason}.",
                inputSchema: planTokenOnly,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_job_status",
                description: "Return the current state of a transfer job. jobID echo invariant: the jobID in the response equals the jobID in the request. States survive coordinator restarts.",
                inputSchema: jobIDOnly,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
            ProjectedTool(
                name: "moot_community_transfer_job_cancel",
                description: "Cancel a transfer job. Returns cancelled{stage}, notFound, alreadyComplete, or failed{reason}.",
                inputSchema: jobIDOnly,
                provenance: .community,
                outputSchema: outcomeSchema
            ),
        ]
    }
}
