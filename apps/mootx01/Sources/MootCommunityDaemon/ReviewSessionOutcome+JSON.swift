// ReviewSessionOutcome+JSON.swift
// JSON encoding of ReviewSessionOutcome as the MCP structured-result envelope; discriminator "outcome".

import AriaMCP
import ServingLib

extension ReviewSessionOutcome {
    /// Encode to the MCP structured-result envelope.
    func toJSONValue() -> JSONValue {
        switch self {
        case .session(let session, let skippedCount):
            return reviewMCPResult(["outcome": .string("session"),
                                    "session": session.toJSONValue(),
                                    "skippedCount": .integer(Int64(skippedCount))])
        case .blocked(let reason):
            return reviewMCPResult(["outcome": .string("blocked"), "reason": .string(reason)])
        }
    }
}
