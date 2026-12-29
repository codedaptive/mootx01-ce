// CancellationStage+JSON.swift
// The contract JSON encoding of CancellationStage.

import Foundation
import AriaMCP
import ServingLib

extension CancellationStage {
    func toJSONValue() -> JSONValue {
        switch self {
        case .beforeCommit:
            return .object(["stage": .string("beforeCommit")])
        case .duringCommit(let c):
            return .object([
                "stage":  .string("duringCommit"),
                "counts": c.toJSONValue(),
            ])
        case .afterCommit(let c):
            return .object([
                "stage":  .string("afterCommit"),
                "counts": c.toJSONValue(),
            ])
        }
    }
}
