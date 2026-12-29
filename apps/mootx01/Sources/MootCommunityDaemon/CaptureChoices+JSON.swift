// CaptureChoices+JSON.swift
// JSON encoding of CaptureChoices as the MCP structured-result shape (contract camelCase keys).

import AriaMCP
import ServingLib

extension CaptureChoices {
    /// Encode to the MCP structured-result shape.
    func toJSONValue() -> JSONValue {
        let destArray = JSONValue.array(destinations.map { $0.toJSONValue() })
        let sensArray = JSONValue.array(sensitivities.map { .string($0.rawValue) })
        let policy = defaultPolicy.toJSONValue()
        let result: [String: JSONValue] = [
            "destinations": destArray,
            "sensitivities": sensArray,
            "defaultPolicy": policy,
        ]
        return mcpStructuredResult(result)
    }
}
