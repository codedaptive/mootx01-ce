import Foundation
import PersistenceKit

extension GrantWireForm {
    /// The `scope_json` text for `scope`.
    package static func json(_ scope: GrantScope) -> String {
        switch scope {
        case .wholeEstate:
            return #"{"type":"wholeEstate"}"#
        case .wing(let name):
            return #"{"type":"wing","name":"# + quoted(name) + "}"
        case .room(let name):
            return #"{"type":"room","name":"# + quoted(name) + "}"
        case .latticeSubtree(let code):
            return #"{"type":"latticeSubtree","udc_code":"# + quoted(code) + "}"
        case .singleRow(let id):
            // Lowercase, as Rust's `Uuid` prints; Swift's `uuidString` is uppercase.
            return #"{"type":"singleRow","id":"# + quoted(id.uuidString.lowercased()) + "}"
        }
    }

    /// The `lifetime_json` text for `lifetime`.
    package static func json(_ lifetime: GrantLifetime) -> String {
        switch lifetime {
        case .permanent:
            return #"{"type":"permanent"}"#
        case .until(let deadline):
            return #"{"type":"until","deadline":"# + quoted(ISO8601.string(from: deadline)) + "}"
        case .decayWindow(let seconds):
            return #"{"type":"decayWindow","seconds":"# + String(seconds) + "}"
        }
    }

    /// `text` as a JSON string literal, escaped exactly as serde_json escapes:
    /// `"` and `\` with a backslash; backspace, form feed, newline, carriage
    /// return and tab by their short escapes; every other control character
    /// below U+0020 as `\u00xx` with lowercase hex; everything else, U+007F and
    /// all non-ASCII included, as raw UTF-8.
    static func quoted(_ text: String) -> String {
        var out = "\""
        for scalar in text.unicodeScalars {
            switch scalar {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\u{08}": out += "\\b"
            case "\u{0C}": out += "\\f"
            case "\n": out += "\\n"
            case "\r": out += "\\r"
            case "\t": out += "\\t"
            default:
                if scalar.value < 0x20 {
                    let hex = String(scalar.value, radix: 16)
                    out += "\\u" + String(repeating: "0", count: 4 - hex.count) + hex
                } else {
                    out.unicodeScalars.append(scalar)
                }
            }
        }
        return out + "\""
    }
}
