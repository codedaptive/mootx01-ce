// ExportScopesResult+JSON.swift
// The contract JSON encoding of ExportScopesResult.

import Foundation
import AriaMCP
import ServingLib

extension ExportScopesResult {
    func toJSONValue() -> JSONValue {
        transferMcpResult([
            "scopes": .array(scopes.map { $0.toJSONValue() }),
        ])
    }
}
