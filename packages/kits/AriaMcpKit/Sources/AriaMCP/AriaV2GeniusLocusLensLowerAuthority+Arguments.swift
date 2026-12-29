// AriaV2GeniusLocusLensLowerAuthority+Arguments.swift — the lens argument readers.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    func string(_ request: AriaV2RecallLensRequest, _ key: String) throws -> String {
        guard let value = request.arguments[key]?.stringValue, !value.isEmpty else {
            throw AriaV2LensLower.refusal("Missing required lens argument '\(key)'.")
        }
        return value
    }

    func boundedStringInteger(
        _ request: AriaV2RecallLensRequest, _ key: String, defaultValue: Int, maximum: Int
    ) throws -> Int {
        guard let supplied = request.arguments[key] else { return defaultValue }
        let value: Int
        if let integer = supplied.integerValue {
            value = Int(integer)
        } else if let raw = supplied.stringValue, let parsed = Int(raw) {
            value = parsed
        } else {
            throw AriaV2LensLower.refusal("Lens argument '\(key)' must be an integer in 1...\(maximum).")
        }
        guard value >= 1, value <= maximum else {
            throw AriaV2LensLower.refusal("Lens argument '\(key)' must be an integer in 1...\(maximum).")
        }
        return value
    }

    func boolean(
        _ request: AriaV2RecallLensRequest, _ key: String, defaultValue: Bool
    ) throws -> Bool {
        guard let supplied = request.arguments[key] else { return defaultValue }
        if let value = supplied.boolValue { return value }
        if let raw = supplied.stringValue, let value = Bool(raw) { return value }
        throw AriaV2LensLower.refusal("Lens argument '\(key)' must be a boolean.")
    }

    func positiveInteger(
        _ request: AriaV2RecallLensRequest, _ key: String, defaultValue: Int
    ) -> Int {
        Int(request.arguments[key]?.integerValue ?? Int64(defaultValue))
    }

    func frame(
        _ request: AriaV2RecallLensRequest,
        context: AriaV2LensLower.Context,
        limitKey: String = "limit"
    ) -> RecallFrame {
        var frame = context.authorizationFrame
        if let limit = request.arguments[limitKey]?.integerValue {
            frame.limit = Int(limit)
        }
        return frame
    }

    /// A lens instant argument (`splitAt`, `endingAt`, `windowStart`,
    /// `windowEnd`): the accept set (`AriaV2Instant`), fractions allowed.
    func iso8601Date(_ request: AriaV2RecallLensRequest, _ key: String) throws -> Date {
        guard let date = AriaV2Instant.date(try string(request, key), fraction: true) else {
            throw AriaV2LensLower.refusal("Lens argument '\(key)' must be an ISO-8601 timestamp.")
        }
        return date
    }

    func stringInteger(
        _ request: AriaV2RecallLensRequest, _ key: String, minimum: Int, maximum: Int
    ) throws -> Int {
        guard let value = Int(try string(request, key)), value >= minimum, value <= maximum else {
            throw AriaV2LensLower.refusal("Lens argument '\(key)' must be an integer in \(minimum)...\(maximum).")
        }
        return value
    }
}
