// ReviewSession+JSON.swift
// JSON encoding of ReviewSession.

import AriaMCP
import ServingLib

extension ReviewSession {
    func toJSONValue() -> JSONValue {
        .object([
            "id": .string(id.uuidString.lowercased()),
            "kind": .string(kind.rawValue),
            "generatedAt": .string(iso8601Encode(generatedAt)),
            "sourceEstateState": .string(sourceEstateState),
            "sections": .array(sections.map { $0.toJSONValue() }),
            "actions": .array(actions.map { $0.toJSONValue() }),
            "duplicateGroups": .array(duplicateGroups.map { $0.toJSONValue() }),
            "completionStatus": completionStatus.toJSONValue(),
        ])
    }
}
