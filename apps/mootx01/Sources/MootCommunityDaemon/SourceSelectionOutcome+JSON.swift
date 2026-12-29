// SourceSelectionOutcome+JSON.swift
// The contract JSON encoding of SourceSelectionOutcome.

import Foundation
import AriaMCP
import ServingLib

extension SourceSelectionOutcome {
    func toJSONValue() -> JSONValue {
        switch self {
        case .selected(let fmt):
            return transferMcpResult([
                "outcome": .string("selected"),
                "format":  fmt.toJSONValue(),
            ])
        case .denied(let reason):
            return transferMcpResult([
                "outcome": .string("denied"),
                "reason":  .string(reason),
            ])
        }
    }
}
