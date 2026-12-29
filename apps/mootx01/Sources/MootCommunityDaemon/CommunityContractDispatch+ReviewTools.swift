// CommunityContractDispatch+ReviewTools.swift
// The review-family tool schemas.

import AriaMCP
import Foundation

extension CommunityContractDispatch {
    // MARK: - Review tool schemas

    var reviewTools: [ProjectedTool] {
        [
            ProjectedTool(
                name: "moot_community_review_dashboard",
                description: "Returns the current review dashboard showing all three review kinds (morning, endOfDay, weekly) with their current status. Read-only — never mutates the estate.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["modes": .object(["type": .string("array")])]),
                    "required": .array([.string("modes")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_review_session",
                description: "Returns or generates the current review session for the given kind. Read-only on the estate — persists only the session record to the sidecar. A session result carries skippedCount: the number of records above the caller's unlock that the session hides, counted, never listed.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object(["kind": .object(["type": .string("string")])]),
                    "required": .array([.string("kind")]),
                    "additionalProperties": .bool(false),
                ]),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "outcome": .object(["type": .string("string")]),
                        "skippedCount": .object(["type": .string("integer")]),
                    ]),
                    "required": .array([.string("outcome")]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_review_apply",
                description: "Apply a review action. Exact actionID retry returns alreadyApplied (idempotent). Returns staleSession if the estate changed since the session was generated.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "actionID": .object(["type": .string("string")]),
                        "sessionID": .object(["type": .string("string")]),
                    ]),
                    "required": .array([.string("actionID"), .string("sessionID")]),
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
                name: "moot_community_review_reverse",
                description: "Reverse a previously applied review action. Refused if the action has not been applied or reversalAvailable is false.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "actionID": .object(["type": .string("string")]),
                        "sessionID": .object(["type": .string("string")]),
                    ]),
                    "required": .array([.string("actionID"), .string("sessionID")]),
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
                name: "moot_community_review_resolve_duplicate",
                description: "Resolve a duplicate group by applying a daemon-owned resolution choice. Idempotent for exact groupID + choiceID retry. Resolves under the caller's unlock: the session lists only records within it, and a record above it is skipped and counted, never tombstoned. Returns partiallyApplied with keptMemoryIDs and skippedCount when some records were kept (once accepted, or a lineage sibling the estate would not tombstone) or skipped (outside the caller's unlock, never named), refused (ever-accepted) when no older record was tombstoned and one was once accepted, and refused (above-unlock) when every older record was outside the caller's unlock when the resolution ran. Sessions are kept per caller unlock.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "groupID": .object(["type": .string("string")]),
                        "choiceID": .object(["type": .string("string")]),
                        "sessionID": .object(["type": .string("string")]),
                    ]),
                    "required": .array([.string("groupID"), .string("choiceID"), .string("sessionID")]),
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
                name: "moot_community_review_complete",
                description: "Complete a review session and return a durable completion receipt. The receipt.sessionID equals the request sessionID. Durable across daemon restarts.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "sessionID": .object(["type": .string("string")]),
                    ]),
                    "required": .array([.string("sessionID")]),
                    "additionalProperties": .bool(false),
                ]),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "outcome": .object(["type": .string("string")]),
                    ]),
                    "required": .array([.string("outcome")]),
                ])
            ),
        ]
    }
}
