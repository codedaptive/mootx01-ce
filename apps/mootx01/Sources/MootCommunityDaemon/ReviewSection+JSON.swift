// ReviewSection+JSON.swift
// JSON encoding of ReviewSection.

import AriaMCP
import ServingLib

extension ReviewSection {
    func toJSONValue() -> JSONValue {
        .object([
            "id": .string(id.uuidString.lowercased()),
            "title": .string(title),
            "items": .array(items.map { $0.toJSONValue() }),
        ])
    }
}
