// TransferPlanOutcome+JSON.swift
// The contract JSON encoding of TransferPlanOutcome.

import Foundation
import AriaMCP
import ServingLib

extension TransferPlanOutcome {
    func toJSONValue() -> JSONValue {
        switch self {
        case .planned(let plan):
            return transferMcpResult([
                "outcome": .string("planned"),
                "plan":    plan.toJSONValue(),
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
