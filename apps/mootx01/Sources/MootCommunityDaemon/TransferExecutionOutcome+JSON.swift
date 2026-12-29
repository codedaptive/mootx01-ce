// TransferExecutionOutcome+JSON.swift
// The contract JSON encoding of TransferExecutionOutcome.

import Foundation
import AriaMCP
import ServingLib

extension TransferExecutionOutcome {
    func toJSONValue() -> JSONValue {
        switch self {
        case .submitted(let jobID):
            return transferMcpResult([
                "outcome": .string("submitted"),
                "jobID":   .string(jobID),
            ])
        case .denied(let reason):
            return transferMcpResult([
                "outcome": .string("denied"),
                "reason":  .string(reason),
            ])
        case .failed(let reason):
            return transferMcpResult([
                "outcome": .string("failed"),
                "reason":  .string(reason),
            ])
        }
    }
}
