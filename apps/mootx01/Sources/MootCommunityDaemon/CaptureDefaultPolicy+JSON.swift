// CaptureDefaultPolicy+JSON.swift
// JSON encoding of CaptureDefaultPolicy.

import AriaMCP
import ServingLib

extension CaptureDefaultPolicy {
    func toJSONValue() -> JSONValue {
        .object([
            "destinationID": .string(destinationID),
            "sensitivity": .string(sensitivity.rawValue),
            "exportEligible": .bool(exportEligible),
            "lanEligible": .bool(lanEligible),
        ])
    }
}
