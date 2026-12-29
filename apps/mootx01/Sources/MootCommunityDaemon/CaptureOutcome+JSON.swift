// CaptureOutcome+JSON.swift
// JSON encoding of CaptureOutcome as the MCP structured-result shape.

import AriaMCP
import ServingLib

extension CaptureOutcome {
    /// Encode to the MCP structured-result shape.
    func toJSONValue() -> JSONValue {
        switch self {
        case let .applied(recordID, effectivePolicy):
            let result: [String: JSONValue] = [
                "outcome": .string("applied"),
                "recordID": .string(recordID.uuidString.lowercased()),
                "effectivePolicy": effectivePolicy.toJSONValue(),
            ]
            return mcpStructuredResult(result)
        case let .refused(field, reason):
            let result: [String: JSONValue] = [
                "outcome": .string("refused"),
                "field": .string(field.rawValue),
                "reason": .string(reason),
            ]
            return mcpStructuredResult(result)
        case let .failed(reason):
            let result: [String: JSONValue] = [
                "outcome": .string("failed"),
                "reason": .string(reason),
            ]
            return mcpStructuredResult(result)
        }
    }
}
