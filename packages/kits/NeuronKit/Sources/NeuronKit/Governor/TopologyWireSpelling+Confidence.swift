// TopologyWireSpelling+Confidence.swift
//
// The topology wire's spelling of a drawer's confidence, read by the snapshot nodes and `TopologyInputsToken`.

import LocusKit

extension TopologyWireSpelling {
    static func confidence(_ confidence: Confidence) -> String {
        switch confidence {
        case .null: "null"
        case .low: "low"
        case .medium: "medium"
        case .high: "high"
        case .verified: "verified"
        }
    }
}
