// TransferCounts+JSON.swift
// The contract JSON encoding of TransferCounts.

import Foundation
import AriaMCP
import ServingLib

extension TransferCounts {
    func toJSONValue() -> JSONValue {
        .object([
            "transferred": .integer(Int64(transferred)),
            "skipped":     .integer(Int64(skipped)),
            "conflicted":  .integer(Int64(conflicted)),
            "excluded":    .integer(Int64(excluded)),
            "failed":      .integer(Int64(failed)),
        ])
    }
}
