// ReviewAction+JSON.swift
// JSON encoding of ReviewAction.

import AriaMCP
import ServingLib

extension ReviewAction {
    func toJSONValue() -> JSONValue {
        .object([
            "id": .string(id.uuidString.lowercased()),
            "expectedEffect": .string(expectedEffect),
            "isReversible": .bool(isReversible),
            "reversalAvailable": .bool(reversalAvailable),
        ])
    }
}
