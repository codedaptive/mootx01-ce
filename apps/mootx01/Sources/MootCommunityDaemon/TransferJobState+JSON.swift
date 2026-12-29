// TransferJobState+JSON.swift
// The contract JSON encoding of TransferJobState.

import Foundation
import AriaMCP
import ServingLib

extension TransferJobState {
    func toJSONValue() -> JSONValue {
        switch self {
        case .queued:
            return .object(["state": .string("queued")])
        case .running(let processed, let total):
            var dict: [String: JSONValue] = ["state": .string("running")]
            if let p = processed { dict["processed"] = .integer(Int64(p)) }
            if let t = total     { dict["total"]     = .integer(Int64(t)) }
            return .object(dict)
        case .waiting(let reason):
            return .object(["state": .string("waiting"), "reason": .string(reason)])
        case .completed(let counts, let receipt):
            return .object([
                "state":   .string("completed"),
                "counts":  counts.toJSONValue(),
                "receipt": .string(receipt),
            ])
        case .failed(let reason, let partial):
            var dict: [String: JSONValue] = [
                "state":  .string("failed"),
                "reason": .string(reason),
            ]
            if let p = partial { dict["partial"] = p.toJSONValue() }
            return .object(dict)
        case .cancelled(let stage):
            return .object([
                "state": .string("cancelled"),
                "stage": stage.toJSONValue(),
            ])
        }
    }
}
