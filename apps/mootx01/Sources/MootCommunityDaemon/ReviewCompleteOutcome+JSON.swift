// ReviewCompleteOutcome+JSON.swift
// JSON encoding of ReviewCompleteOutcome as the MCP structured-result envelope; discriminator "outcome".

import AriaMCP
import ServingLib

extension ReviewCompleteOutcome {
    /// Encode to the MCP structured-result envelope.
    func toJSONValue() -> JSONValue {
        switch self {
        case .completed(let receipt):
            return reviewMCPResult([
                "outcome": .string("completed"),
                "receipt": receipt.toJSONValue(),
            ])
        case .refused(let reason):
            return reviewMCPResult(["outcome": .string("refused"), "reason": .string(reason)])
        case .failed(let reason):
            return reviewMCPResult(["outcome": .string("failed"), "reason": .string(reason)])
        }
    }
}
