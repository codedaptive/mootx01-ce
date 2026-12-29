// FixtureRegeneratorTests+Support.swift: inputSchema key readers and the sorted-key JSON serializer the fixture regenerator writes with.

import Foundation
import Testing
import AriaMCPWire
import ServingLib
@testable import AriaMCP

extension FixtureRegeneratorTests {

    // MARK: - Schema helpers

    /// Returns the names of the properties in an inputSchema object, sorted.
    func inputSchemaPropertyNames(_ schema: JSONValue) -> [String] {
        guard case .object(let obj) = schema,
              case .object(let props) = obj["properties"] else { return [] }
        return props.keys.sorted()
    }

    /// Returns the required key names from an inputSchema's "required" array,
    /// preserving the order in which they appear in the schema.
    func inputSchemaRequiredKeys(_ schema: JSONValue) -> [String] {
        guard case .object(let obj) = schema,
              case .array(let req) = obj["required"] else { return [] }
        return req.compactMap {
            if case .string(let s) = $0 { return s } else { return nil }
        }
    }

    // MARK: - Sorted-key JSON serializer

    /// Serializes a JSONValue tree with all object keys sorted alphabetically.
    /// Arrays preserve element order. Indentation is 2 spaces per level.
    ///
    /// Sorting object keys will reorder keys inside rows that are otherwise
    /// unchanged — that is expected and the price of reproducible output.
    func sortedJSON(_ value: JSONValue, indent: Int) -> String {
        let pad   = String(repeating: " ", count: indent)
        let inner = String(repeating: " ", count: indent + 2)

        switch value {
        case .null:
            return "null"
        case .bool(let b):
            return b ? "true" : "false"
        case .integer(let i):
            return "\(i)"
        case .double(let d):
            // Whole doubles serialize without a decimal point.
            if d.truncatingRemainder(dividingBy: 1) == 0,
               d.isFinite,
               d >= Double(Int64.min),
               d <= Double(Int64.max) {
                return "\(Int64(d))"
            }
            return "\(d)"
        case .string(let s):
            return "\"\(jsonEscape(s))\""
        case .array(let arr):
            if arr.isEmpty { return "[]" }
            let items = arr.map { inner + sortedJSON($0, indent: indent + 2) }
            return "[\n" + items.joined(separator: ",\n") + "\n" + pad + "]"
        case .object(let dict):
            if dict.isEmpty { return "{}" }
            let pairs = dict.keys.sorted().map { key in
                "\(inner)\"\(jsonEscape(key))\": \(sortedJSON(dict[key]!, indent: indent + 2))"
            }
            return "{\n" + pairs.joined(separator: ",\n") + "\n" + pad + "}"
        }
    }

    /// Escapes a Swift string for embedding in a JSON string literal.
    func jsonEscape(_ s: String) -> String {
        var out = ""
        for scalar in s.unicodeScalars {
            switch scalar.value {
            case 0x22: out += "\\\""
            case 0x5C: out += "\\\\"
            case 0x08: out += "\\b"
            case 0x0C: out += "\\f"
            case 0x0A: out += "\\n"
            case 0x0D: out += "\\r"
            case 0x09: out += "\\t"
            default:
                if scalar.value < 0x20 {
                    out += String(format: "\\u%04X", scalar.value)
                } else {
                    out += String(scalar)
                }
            }
        }
        return out
    }
}
