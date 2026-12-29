// ObsidianDisableOutcome+JSON.swift
// JSON encoding of ObsidianDisableOutcome.

import AriaMCP
import ServingLib

extension ObsidianDisableOutcome {
    func toJSONValue() -> JSONValue {
        var dict: [String: JSONValue] = [:]
        switch self {
        case .disabledOnly:
            dict["outcome"] = .string("disabledOnly")
        case .disabledAndRemoved:
            dict["outcome"] = .string("disabledAndRemoved")
        case let .failed(reason):
            dict["outcome"] = .string("failed")
            dict["reason"] = .string(reason)
        }
        return obsidianMcpResult(dict)
    }
}
