// DuplicateResolutionChoice+JSON.swift
// JSON encoding of DuplicateResolutionChoice.

import AriaMCP
import ServingLib

extension DuplicateResolutionChoice {
    func toJSONValue() -> JSONValue {
        .object([
            "id": .string(id.uuidString.lowercased()),
            "description": .string(description),
        ])
    }
}
