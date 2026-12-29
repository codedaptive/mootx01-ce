// ReviewDashboard+JSON.swift
// JSON encoding of ReviewDashboard as the MCP structured-result envelope.

import AriaMCP
import ServingLib

extension ReviewDashboard {
    /// Encode to the MCP structured-result envelope.
    func toJSONValue() -> JSONValue {
        let modesArray = JSONValue.array(modes.map { $0.toJSONValue() })
        return reviewMCPResult(["modes": modesArray])
    }
}
