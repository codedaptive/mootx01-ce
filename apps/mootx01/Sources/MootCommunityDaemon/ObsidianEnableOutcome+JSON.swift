// ObsidianEnableOutcome+JSON.swift
// JSON encoding of ObsidianEnableOutcome.

import AriaMCP
import ServingLib

extension ObsidianEnableOutcome {
    func toJSONValue() -> JSONValue {
        var dict: [String: JSONValue] = [:]
        switch self {
        case .enabled:
            dict["outcome"] = .string("enabled")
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
