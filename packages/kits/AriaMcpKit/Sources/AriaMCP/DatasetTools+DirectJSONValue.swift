// DatasetTools+DirectJSONValue.swift
// TypedValue to JSON for the v2 dataset query and stats lowers.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func directJSONValue(_ value: TypedValue) -> JSONValue {
        switch value {
        case .null: return .null
        case .bool(let value): return .bool(value)
        case .int(let value), .bitmap(let value): return .integer(value)
        case .float(let value): return .double(value)
        case .text(let value): return .string(value)
        // UUIDs use lowercase text; timestamps use whole-second ISO-8601 with Z.
        // Opaque values use type-only placeholders without exposing their contents.
        case .uuid(let value): return .string(value.uuidString.lowercased())
        // BUG K-159: at the ancient end of the range Foundation's ISO8601DateFormatter
        // prints -62135596800000 ms as `0001-01-03T00:00:00Z` while the Rust port prints
        // `0001-01-01T00:00:00Z`; the cause is not yet ruled.
        case .timestamp(let value): return .string(ISO8601DateFormatter().string(from: value))
        default: return .string(typedValueToString(value))
        }
    }
}
