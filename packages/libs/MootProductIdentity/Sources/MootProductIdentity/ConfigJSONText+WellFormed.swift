// ConfigJSONText+WellFormed.swift — the well-formedness check of the readability rule.

import Foundation

extension ConfigJSONText {

    /// Whether `data` is text both parsers read alike: valid UTF-8 with no byte
    /// order mark and no control byte but tab, line feed and carriage return
    /// (Foundation also reads UTF-16, whose NUL bytes are valid UTF-8, and a BOM;
    /// serde_json reads neither, and JSON allows no raw control character); no
    /// comma before a closing `}` or `]` (Foundation accepts a trailing comma;
    /// serde_json refuses it); containers nested at most `maximumNesting` deep;
    /// every number literal within `numberBounds`, because past them the two
    /// parsers give different verdicts (Foundation reads `-1e400` as -infinity and
    /// refuses 167-digit integers, `1e-1000`, long leading-zero fractions and some
    /// long literals with an exponent that serde_json reads); and the whole text
    /// parses strictly through `JSONSerialization`, whose accept or refuse verdict
    /// inside the bounds matches serde_json's `Value`. This library reads
    /// `config.json` only through `JSONSerialization`, so that strict parse is the
    /// parser that decides for it. Strings are skipped for the comma and nesting
    /// rules, so their contents never count there.
    ///
    /// `Settings` calls `readable`, which runs this check, before it reads any
    /// `config.json` value. Rust: `is_well_formed`.
    static func wellFormed(_ data: Data) -> Bool {
        let bytes = [UInt8](data)
        guard String(data: data, encoding: .utf8) != nil, !bytes.starts(with: [0xEF, 0xBB, 0xBF]),
              !bytes.contains(where: { $0 < 0x20 && $0 != 0x09 && $0 != 0x0A && $0 != 0x0D }) else { return false }
        var depth = 0, afterComma = false, index = 0
        while index < bytes.count {
            switch bytes[index] {
            case UInt8(ascii: "\""):
                index += 1
                while index < bytes.count, bytes[index] != UInt8(ascii: "\"") {
                    index += bytes[index] == UInt8(ascii: "\\") ? 2 : 1
                }
                afterComma = false
            case UInt8(ascii: "{"), UInt8(ascii: "["):
                depth += 1
                if depth > maximumNesting { return false }
                afterComma = false
            case UInt8(ascii: "}"), UInt8(ascii: "]"):
                if afterComma { return false }
                // Never below zero, as Rust's saturating count, so a stray closer counts alike.
                depth = max(0, depth - 1)
            case UInt8(ascii: ","): afterComma = true
            case 0x20, 0x09, 0x0A, 0x0D: break
            case UInt8(ascii: "-"), 0x30...0x39:
                var end = index
                guard numberWithinBounds(bytes, from: index, end: &end) else { return false }
                index = max(index, end - 1)
                afterComma = false
            default: afterComma = false
            }
            index += 1
        }
        return (try? JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed)) != nil
    }
}
