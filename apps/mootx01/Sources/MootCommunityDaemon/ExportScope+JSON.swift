// ExportScope+JSON.swift
// The contract JSON encoding of ExportScope.

import Foundation
import AriaMCP
import ServingLib

extension ExportScope {
    func toJSONValue() -> JSONValue {
        .object([
            "scopeToken":     .string(scopeToken),
            "candidateCount": .integer(Int64(candidateCount)),
            "description":    .string(description),
        ])
    }
}
