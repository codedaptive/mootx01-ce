// ReviewCompletionReceipt+JSON.swift
// JSON encoding of ReviewCompletionReceipt, camelCase keys exactly as the contract defines them.

import AriaMCP
import ServingLib

extension ReviewCompletionReceipt {
    /// Encode to a JSONValue object (not the MCP envelope — used as a nested value).
    func toJSONValue() -> JSONValue {
        .object([
            "sessionID": .string(sessionID.uuidString.lowercased()),
            "completedAt": .string(iso8601Encode(completedAt)),
            "summary": .string(summary),
        ])
    }
}
