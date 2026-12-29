// JSONCanonicalValue.swift
//
// The minimal JSON model behind the tunnel review ledger codec, and its
// parser. The canonical serializer is in JSONCanonicalValue+CanonicalSerialization.swift.

import Foundation

// MARK: - Canonical JSON value

/// Minimal JSON model with a canonical serializer, shared by the ledger
/// codec. Exists (instead of `JSONSerialization`) because the output
/// must be byte-identical to the Rust port: `JSONSerialization` escapes
/// forward slashes, its `.sortedKeys` ordering is a platform detail,
/// and neither is contractual. This serializer is the contract.
enum JSONCanonicalValue: Sendable, Equatable {
    case null
    case bool(Bool)
    case int(Int64)
    case double(Double)
    case string(String)
    case array([JSONCanonicalValue])
    // Pairs preserve parse order; canonicalSerialized() sorts by key.
    indirect case object([(key: String, value: JSONCanonicalValue)])

    static func == (lhs: JSONCanonicalValue, rhs: JSONCanonicalValue) -> Bool {
        lhs.canonicalSerialized() == rhs.canonicalSerialized()
    }

    // MARK: Parse (via JSONSerialization, then typed)

    /// Parse a JSON document string. Throws on malformed input.
    static func parse(_ text: String) throws -> JSONCanonicalValue {
        let data = Data(text.utf8)
        let any = try JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed])
        return from(any: any)
    }

    private static func from(any: Any) -> JSONCanonicalValue {
        switch any {
        case is NSNull:
            return .null
        case let n as NSNumber:
            // NSNumber collapses Bool/Int/Double — recover the JSON type.
            // CFBoolean detection first: `n as? Bool` alone would also
            // match 0/1 integers.
            if CFGetTypeID(n) == CFBooleanGetTypeID() {
                return .bool(n.boolValue)
            }
            // JSONSerialization parses integer tokens to non-float
            // objCTypes and float tokens (e.g. "2.0") to "d"/"f" — use
            // that to keep the source token class through round-trips.
            let objCType = String(cString: n.objCType)
            if objCType != "d" && objCType != "f" {
                return .int(n.int64Value)
            }
            return .double(n.doubleValue)
        case let s as String:
            return .string(s)
        case let a as [Any]:
            return .array(a.map(from(any:)))
        case let o as [String: Any]:
            // Sort at parse time: parse order from JSONSerialization
            // dictionaries is arbitrary, canonical order is not.
            let pairs = o
                .map { (key: $0.key, value: from(any: $0.value)) }
                .sorted { $0.key.utf8Lexicographic($1.key) }
            return .object(pairs)
        default:
            // JSONSerialization only produces the cases above; this arm
            // is unreachable but total.
            return .null
        }
    }
}
