// AriaV2GeniusLocusLensLowerAuthority+LensInputs.swift — typed lens inputs: peer estate, fields, target and reference.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    func comparisonHandle(
        _ request: AriaV2RecallLensRequest, context: AriaV2LensLower.Context
    ) throws -> EstateHandle {
        guard let id = UUID(uuidString: try string(request, "comparison_estate_id")),
              let handle = context.comparisonHandles[id],
              handle.estateUUID != self.handle.estateUUID else {
            throw AriaV2LensLower.refusal("The requested comparison estate is unavailable to this caller.")
        }
        return handle
    }

    func complexityField(
        _ request: AriaV2RecallLensRequest, _ key: String
    ) throws -> String {
        let value = try string(request, key)
        guard ["room", "wing", "addedBy", "embeddingModelID"].contains(value) else {
            throw AriaV2LensLower.refusal("\(key) is not available for estate complexity.")
        }
        return value
    }

    func optionalComplexityField(
        _ request: AriaV2RecallLensRequest, _ key: String
    ) throws -> String? {
        guard request.arguments[key] != nil else { return nil }
        return try complexityField(request, key)
    }

    func targetOutcome(_ request: AriaV2RecallLensRequest) throws -> UInt8 {
        let kind: ContentKind? = switch try string(request, "targetKind") {
        case "prose": .prose
        case "code": .code
        case "transcript": .transcript
        case "list": .list
        case "structuredJSON": .structuredJSON
        case "imageCaption": .imageCaption
        case "fingerprintOnly": .fingerprintOnly
        case "dataset": .dataset
        default: nil
        }
        guard let kind, kind != .dataset else {
            throw AriaV2LensLower.refusal("targetKind is not available for the anticipate lens.")
        }
        return UInt8(kind.rawValue)
    }

    func reference(_ request: AriaV2RecallLensRequest) throws -> [(label: String, mass: Double)] {
        guard let values = request.arguments["reference"]?.arrayValue else { return [] }
        return try values.enumerated().map { index, value in
            guard let object = value.objectValue,
                  let label = object["label"]?.stringValue,
                  let mass = number(object["mass"]),
                  !label.isEmpty else {
                throw AriaV2LensLower.refusal("reference[\(index)] must contain a non-empty label and numeric mass.")
            }
            return (label, mass)
        }
    }

    private func number(_ value: JSONValue?) -> Double? {
        switch value {
        case .some(.integer(let value)): Double(value)
        case .some(.double(let value)) where value.isFinite: value
        default: nil
        }
    }
}
