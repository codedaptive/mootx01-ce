// ExportDestinationOutcome+JSON.swift
// The contract JSON encoding of ExportDestinationOutcome.

import Foundation
import AriaMCP
import ServingLib

extension ExportDestinationOutcome {
    func toJSONValue() -> JSONValue {
        switch self {
        case .selected:
            return transferMcpResult(["outcome": .string("selected")])
        case .denied(let reason):
            return transferMcpResult([
                "outcome": .string("denied"),
                "reason":  .string(reason),
            ])
        }
    }
}
