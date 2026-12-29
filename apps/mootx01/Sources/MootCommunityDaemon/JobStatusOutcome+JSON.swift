// JobStatusOutcome+JSON.swift
// The contract JSON encoding of JobStatusOutcome.

import Foundation
import AriaMCP
import ServingLib

extension JobStatusOutcome {
    func toJSONValue() -> JSONValue {
        switch self {
        case .status(let jobID, let jobState):
            return transferMcpResult([
                "outcome":  .string("status"),
                "jobID":    .string(jobID),
                "jobState": jobState.toJSONValue(),
            ])
        case .notFound:
            return transferMcpResult(["outcome": .string("notFound")])
        case .failed(let reason):
            return transferMcpResult([
                "outcome": .string("failed"),
                "reason":  .string(reason),
            ])
        }
    }
}
