// JSONCanonicalValue+CanonicalSerialization.swift
//
// The canonical serializer of JSONCanonicalValue: compact, sorted keys,
// serde_json-compatible escaping.

import Foundation

extension JSONCanonicalValue {

    // MARK: Canonical serialization

    /// Compact, sorted-key, serde_json-escaping-compatible output. See
    /// the determinism contract in the TunnelReviewLedger.swift header.
    func canonicalSerialized() -> String {
        var out = ""
        write(into: &out)
        return out
    }

    private func write(into out: inout String) {
        switch self {
        case .null:
            out += "null"
        case .bool(let b):
            out += b ? "true" : "false"
        case .int(let i):
            out += String(i)
        case .double(let d):
            if d.rounded() == d, abs(d) < 9.007199254740992e15 {
                // Integral doubles emit as "<n>.0" in both ports (Rust
                // f64 Display does the same), keeping the float/int
                // token distinction stable through round-trips.
                out += "\(Int64(d)).0"
            } else {
                // Shortest round-trip representation. Swift's Double
                // description and Rust's f64 Display both use
                // shortest-repr algorithms; documented as best-effort
                // for unknown-key floats (ledger fields never hit this).
                out += "\(d)"
            }
        case .string(let s):
            Self.writeEscaped(s, into: &out)
        case .array(let items):
            out += "["
            for (i, item) in items.enumerated() {
                if i > 0 { out += "," }
                item.write(into: &out)
            }
            out += "]"
        case .object(let pairs):
            let sorted = pairs.sorted { $0.key.utf8Lexicographic($1.key) }
            out += "{"
            for (i, pair) in sorted.enumerated() {
                if i > 0 { out += "," }
                Self.writeEscaped(pair.key, into: &out)
                out += ":"
                pair.value.write(into: &out)
            }
            out += "}"
        }
    }

    /// serde_json-compatible string escaping: `\"`, `\\`, `\b`, `\f`,
    /// `\n`, `\r`, `\t`, `\u00xx` (lowercase hex) for other control
    /// characters; all other scalars raw.
    private static func writeEscaped(_ s: String, into out: inout String) {
        out += "\""
        for scalar in s.unicodeScalars {
            switch scalar {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\u{08}": out += "\\b"
            case "\u{0C}": out += "\\f"
            case "\n": out += "\\n"
            case "\r": out += "\\r"
            case "\t": out += "\\t"
            case let c where c.value < 0x20:
                out += String(format: "\\u%04x", c.value)
            default:
                out.unicodeScalars.append(scalar)
            }
        }
        out += "\""
    }
}
