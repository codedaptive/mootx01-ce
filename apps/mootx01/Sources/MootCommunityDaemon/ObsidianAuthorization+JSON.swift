// ObsidianAuthorization+JSON.swift
// JSON encoding of ObsidianAuthorization.

import AriaMCP
import ServingLib

extension ObsidianAuthorization {
    func toJSONValue() -> JSONValue {
        var dict: [String: JSONValue] = [:]
        switch self {
        case .missing:
            dict["state"] = .string("missing")
        case let .valid(vaultURL, displayName):
            dict["state"] = .string("valid")
            dict["vaultURL"] = .string(vaultURL)
            dict["displayName"] = .string(displayName)
        case let .needsRenewal(vaultURL, displayName, reason):
            dict["state"] = .string("needsRenewal")
            dict["vaultURL"] = .string(vaultURL)
            dict["displayName"] = .string(displayName)
            dict["reason"] = .string(reason)
        }
        return obsidianMcpResult(dict)
    }
}
