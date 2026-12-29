// TransferFormat+JSON.swift
// The contract JSON encoding of TransferFormat.

import Foundation
import AriaMCP
import ServingLib

extension TransferFormat {
    func toJSONValue() -> JSONValue {
        .object([
            "name": .string(name),
            "recognized": .bool(recognized),
        ])
    }
}
