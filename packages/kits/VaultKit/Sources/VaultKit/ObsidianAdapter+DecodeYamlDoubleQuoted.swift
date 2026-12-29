import Foundation

extension ObsidianAdapter {
    /// Decode a raw YAML value string that may be double-quoted.
    ///
    /// If `raw` is wrapped in `"…"` (starts and ends with a double-quote
    /// character), the outer quotes are stripped and the escape sequences
    /// that `yamlScalarQuote` produces are decoded:
    ///   - `\"` → `"`
    ///   - `\\` → `\`
    ///   - `\n` → LF
    ///   - `\r` → CR
    ///   - `\t` → TAB
    ///   - `\uXXXX` → the Unicode scalar with that hex code
    ///
    /// Non-quoted values (no surrounding `"`) are returned unchanged so that
    /// pre-existing vaults written with bare scalar values continue to parse
    /// correctly (backward-compatible).
    static func decodeYamlDoubleQuoted(_ raw: String) -> String {
        guard raw.count >= 2,
              raw.first == "\"",
              raw.last == "\"" else {
            // Not a double-quoted value — pass through unchanged.
            return raw
        }
        // Strip outer quotes.
        let inner = String(raw.dropFirst().dropLast())
        var result = ""
        var iter = inner.unicodeScalars.makeIterator()
        while let s = iter.next() {
            if s == "\\" {
                guard let next = iter.next() else {
                    result.unicodeScalars.append(s)
                    break
                }
                switch next {
                case "\"": result.append("\"")
                case "\\": result.append("\\")
                case "n":  result.append("\n")
                case "r":  result.append("\r")
                case "t":  result.append("\t")
                case "u":
                    // \uXXXX — consume exactly 4 hex digits.
                    var hex = ""
                    for _ in 0..<4 {
                        guard let d = iter.next() else { break }
                        hex.unicodeScalars.append(d)
                    }
                    if let codePoint = UInt32(hex, radix: 16),
                       let scalar = Unicode.Scalar(codePoint) {
                        result.unicodeScalars.append(scalar)
                    } else {
                        // Malformed \uXXXX — emit as-is (defensive).
                        result += "\\u" + hex
                    }
                default:
                    // Unknown escape — keep backslash and character.
                    result.unicodeScalars.append(s)
                    result.unicodeScalars.append(next)
                }
            } else {
                result.unicodeScalars.append(s)
            }
        }
        return result
    }
}
