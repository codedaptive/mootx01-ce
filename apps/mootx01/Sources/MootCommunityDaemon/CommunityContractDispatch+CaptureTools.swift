// CommunityContractDispatch+CaptureTools.swift
// The capture-family tool schemas.

import AriaMCP
import Foundation

extension CommunityContractDispatch {
    // MARK: - Capture tool schemas

    var captureTools: [ProjectedTool] {
        [
            ProjectedTool(
                name: "moot_community_capture_choices",
                description:
                    "Returns the available capture destinations (real rooms from the current "
                    + "estate), the four sensitivity levels, and the private-leaning default "
                    + "policy. Read-only — never mutates the estate.",
                inputSchema: emptySchema(),
                provenance: .community,
                outputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "destinations": .object(["type": .string("array")]),
                        "sensitivities": .object(["type": .string("array")]),
                        "defaultPolicy": .object(["type": .string("object")]),
                    ]),
                    "required": .array([
                        .string("destinations"),
                        .string("sensitivities"),
                        .string("defaultPolicy"),
                    ]),
                ])
            ),
            ProjectedTool(
                name: "moot_community_capture",
                description:
                    "Validate and persist a capture record. Returns applied{recordID, effectivePolicy} "
                    + "on success, refused{field, reason} on validation failure, or failed{reason} "
                    + "on an unexpected error. Exact requestID retries return the original receipt "
                    + "(idempotent). Same requestID with different payload returns request-conflict.",
                inputSchema: .object([
                    "type": .string("object"),
                    "properties": .object([
                        "requestID":     .object(["type": .string("string")]),
                        "subject":       .object(["type": .string("string")]),
                        "content":       .object(["type": .string("string")]),
                        "destinationID": .object(["type": .string("string")]),
                        "sensitivity":   .object(["type": .string("string")]),
                        "exportEligible": .object(["type": .string("boolean")]),
                        "lanEligible":   .object(["type": .string("boolean")]),
                    ]),
                    "required": .array([
                        .string("requestID"), .string("subject"), .string("content"),
                        .string("destinationID"), .string("sensitivity"),
                        .string("exportEligible"), .string("lanEligible"),
                    ]),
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
