// CommunityContractDispatch+ObsidianTools.swift
// The obsidian-family tool schemas.

import AriaMCP
import Foundation

extension CommunityContractDispatch {
    // MARK: - Obsidian tool schemas

    var obsidianTools: [ProjectedTool] {
        [
            ProjectedTool(
                name: "moot_community_obsidian_status",
                description: "Returns the current Obsidian continuous-sync service status. Read-only.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["state": .object(["type": .string("string")])]),
                    "required": .array([.string("state")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_obsidian_authorization",
                description: "Returns the current Obsidian vault authorization state: missing, valid, or needsRenewal. Read-only.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["state": .object(["type": .string("string")])]),
                    "required": .array([.string("state")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_obsidian_select_vault",
                description: "Select the Obsidian vault from a base64-encoded bookmark and a display name. Returns selected{vaultURL, displayName} on success or denied{reason} on failure.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "bookmark":    .object(["type": .string("string")]),
                        "displayName": .object(["type": .string("string")]),
                    ]),
                    "required": .array([.string("bookmark"), .string("displayName")]),
                    "additionalProperties": .bool(false),
                ]),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["outcome": .object(["type": .string("string")])]),
                    "required": .array([.string("outcome")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_obsidian_enable",
                description: "Enable the Obsidian continuous-sync service. Requires valid vault authorization. Returns enabled, refused{reason}, or failed{reason}.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["outcome": .object(["type": .string("string")])]),
                    "required": .array([.string("outcome")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_obsidian_disable",
                description: "Disable the Obsidian continuous-sync service. Vault content is preserved on disk. Returns disabledOnly, disabledAndRemoved, or failed{reason}.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["outcome": .object(["type": .string("string")])]),
                    "required": .array([.string("outcome")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_obsidian_retry",
                description: "Retry the sync service after a retryable interruption. Returns restarted, refused{sync-not-retryable}, or failed{reason}.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["outcome": .object(["type": .string("string")])]),
                    "required": .array([.string("outcome")]),
                ])
            ),
        ]
    }
}
