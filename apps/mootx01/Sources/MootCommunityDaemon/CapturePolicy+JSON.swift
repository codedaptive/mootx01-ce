// CapturePolicy+JSON.swift
// JSON encoding of CapturePolicy.

import AriaMCP
import ServingLib

extension CapturePolicy {
    func toJSONValue() -> JSONValue {
        .object([
            "destination": destination.toJSONValue(),
            "sensitivity": .string(sensitivity.rawValue),
            "exportEligible": .bool(exportEligible),
            "lanEligible": .bool(lanEligible),
        ])
    }
}
