// JobCancelOutcome+JSON.swift
// The contract JSON encoding of JobCancelOutcome.

import Foundation
import AriaMCP
import ServingLib

extension JobCancelOutcome {
    func toJSONValue() -> JSONValue {
        switch self {
        case .cancelled(let stage):
            return transferMcpResult([
                "outcome": .string("cancelled"),
                "stage":   stage.toJSONValue(),
            ])
        case .notFound:
            return transferMcpResult(["outcome": .string("notFound")])
        case .alreadyComplete:
            return transferMcpResult(["outcome": .string("alreadyComplete")])
        case .failed(let reason):
            return transferMcpResult([
                "outcome": .string("failed"),
                "reason":  .string(reason),
            ])
        }
    }
}
