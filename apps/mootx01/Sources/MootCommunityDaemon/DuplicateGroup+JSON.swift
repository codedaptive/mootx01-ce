// DuplicateGroup+JSON.swift
// JSON encoding of DuplicateGroup.

import AriaMCP
import ServingLib

extension DuplicateGroup {
    func toJSONValue() -> JSONValue {
        .object([
            "id": .string(id.uuidString.lowercased()),
            "reason": .string(reason),
            "recordIDs": .array(recordIDs.map { .string($0.uuidString.lowercased()) }),
            "choices": .array(choices.map { $0.toJSONValue() }),
        ])
    }
}
