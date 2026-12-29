// VaultSelectionOutcome+JSON.swift
// JSON encoding of VaultSelectionOutcome.

import AriaMCP
import ServingLib

extension VaultSelectionOutcome {
    func toJSONValue() -> JSONValue {
        var dict: [String: JSONValue] = [:]
        switch self {
        case let .selected(vaultURL, displayName):
            dict["outcome"] = .string("selected")
            dict["vaultURL"] = .string(vaultURL)
            dict["displayName"] = .string(displayName)
        case let .denied(reason):
            dict["outcome"] = .string("denied")
            dict["reason"] = .string(reason)
        }
        return obsidianMcpResult(dict)
    }
}
