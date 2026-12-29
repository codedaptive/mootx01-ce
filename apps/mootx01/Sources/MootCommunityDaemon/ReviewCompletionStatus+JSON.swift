// ReviewCompletionStatus+JSON.swift
// JSON encoding of ReviewCompletionStatus; discriminator "state".

import AriaMCP
import ServingLib

extension ReviewCompletionStatus {
    func toJSONValue() -> JSONValue {
        switch self {
        case .notStarted:
            return .object(["state": .string("notStarted")])
        case .inProgress:
            return .object(["state": .string("inProgress")])
        case .completed(let receipt):
            return .object([
                "state": .string("completed"),
                "receipt": receipt.toJSONValue(),
            ])
        }
    }
}
