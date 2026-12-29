// ReviewItem+JSON.swift
// JSON encoding of ReviewItem.

import AriaMCP
import ServingLib

extension ReviewItem {
    func toJSONValue() -> JSONValue {
        .object([
            "id": .string(id.uuidString.lowercased()),
            "subject": .string(subject),
            "detail": .string(detail),
        ])
    }
}
