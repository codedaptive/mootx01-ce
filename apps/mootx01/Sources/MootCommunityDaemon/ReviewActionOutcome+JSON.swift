// ReviewActionOutcome+JSON.swift
// JSON encoding of ReviewActionOutcome as the MCP structured-result envelope; discriminator "outcome".

import AriaMCP
import ServingLib

extension ReviewActionOutcome {
    /// Encode to the MCP structured-result envelope.
    func toJSONValue() -> JSONValue {
        switch self {
        case .applied:
            return reviewMCPResult(["outcome": .string("applied")])
        case .partiallyApplied(let kept, let skipped):
            return reviewMCPResult(["outcome": .string("partiallyApplied"),
                                    "keptMemoryIDs": .array(kept.map { .string($0) }),
                                    "skippedCount": .integer(Int64(skipped))])
        case .alreadyApplied:
            return reviewMCPResult(["outcome": .string("alreadyApplied")])
        case .staleSession:
            return reviewMCPResult(["outcome": .string("staleSession")])
        case .conflict(let reason):
            return reviewMCPResult(["outcome": .string("conflict"), "reason": .string(reason)])
        case .refused(let reason):
            return reviewMCPResult(["outcome": .string("refused"), "reason": .string(reason)])
        case .failed(let reason):
            return reviewMCPResult(["outcome": .string("failed"), "reason": .string(reason)])
        }
    }
}
