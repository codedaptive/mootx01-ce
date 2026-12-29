// ObsidianRetryOutcome+JSON.swift
// JSON encoding of ObsidianRetryOutcome.

import AriaMCP
import ServingLib

extension ObsidianRetryOutcome {
    func toJSONValue() -> JSONValue {
        var dict: [String: JSONValue] = [:]
        switch self {
        case .restarted:
            dict["outcome"] = .string("restarted")
        case let .refused(reason):
            dict["outcome"] = .string("refused")
            dict["reason"] = .string(reason)
        case let .failed(reason):
            dict["outcome"] = .string("failed")
            dict["reason"] = .string(reason)
        }
        return obsidianMcpResult(dict)
    }
}
