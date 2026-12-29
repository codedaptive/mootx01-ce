// DatasetTools+TypedValueToString.swift
// TypedValue to human-readable text.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension DatasetTools {

    // MARK: - TypedValue → string (f64 wire discipline)

    /// Serialize a TypedValue to its human-readable text form for tool output.
    ///
    /// Float discipline: Double uses Swift's String(d), the shortest decimal
    /// roundtrip representation (f64).
    /// Never Float32: no narrowing cast at any point in this file.
    /// Selected query/stats JSON calls this helper only for opaque placeholders;
    /// directJSONValue handles scalar JSON values without this text conversion.
    static func typedValueToString(_ v: TypedValue) -> String {
        switch v {
        case .null:        return "null"
        case .bool(let b): return b ? "true" : "false"
        // TypedValue.int carries Int64 (exact, no float rounding).
        case .int(let i):  return "\(i)"
        case .bitmap(let i): return "\(i)"
        // f64 shortest roundtrip: String(d) uses Double's CustomStringConvertible
        // which in Swift 5.9+ produces the shortest roundtrip decimal string.
        case .float(let d): return String(d)
        case .text(let s):
            // Escapes per Unicode scalar, matching the Rust dataset_tools.rs rule:
            // backslash doubles, quote becomes backslash-quote. Not reached from the
            // production path: directJSONValue returns text before its default arm
            // calls this function.
            let escaped = ScalarText.mapScalars(s) { u in
                switch u {
                case "\\": return "\\\\"
                case "\"": return "\\\""
                default: return String(Character(u))
                }
            }
            return "\"\(escaped)\""
        case .uuid(let u): return "\"\(u.uuidString)\""
        case .timestamp(let date):
            let fmt = ISO8601DateFormatter()
            return "\"\(fmt.string(from: date))\""
        default:
            return "<\(v.typeDescription)>"
        }
    }
}
