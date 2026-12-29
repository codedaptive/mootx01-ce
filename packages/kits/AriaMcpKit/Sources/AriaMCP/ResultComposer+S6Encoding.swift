import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - S6 encoding helpers

    /// Encode one S6 cell value for presentation.
    /// Text cells are quoted by `s6QuoteIfNeeded` when they require it.
    public static func s6EncodeCell(_ value: TabularCellValue) -> String {
        switch value {
        case .text(let s):
            return s6QuoteIfNeeded(s)
        case .integer(let i):
            return String(i)
        case .float(let d):
            // Shortest-roundtrip f64 text; whole values retain ".0" (K-159).
            // The dataset text parity fixture checks this helper separately from live output.
            return String(d)
        case .bool(let b):
            return b ? "true" : "false"
        }
    }

    /// Join a row of S6-encoded fields using the standard separator.
    /// S6 is exempt from the middle-dot replacement rule, so the separator
    /// CAN appear inside double-quoted values.
    static func s6JoinRow(_ fields: [String]) -> String {
        fields.joined(separator: sep)
    }

    /// Quote an S6 text cell when it contains the separator sequence, a
    /// double-quote, a LF or CR, or a leading or trailing U+0020 (no other
    /// White_Space triggers it). Each test is made per Unicode scalar, so a
    /// delimiter followed by a combining mark is still a delimiter. Inside the
    /// quotes, a LF, a lone CR or a CRLF pair each render as the two-character
    /// `\n`; a backslash is not escaped. Embedded double-quotes render as `""`;
    /// other content is left as-is inside the double-quote envelope.
    public static func s6QuoteIfNeeded(_ s: String) -> String {
        let scalars = s.unicodeScalars
        let needsQuoting = ScalarText.contains(s, sequence: sep) ||
                           scalars.contains("\"") ||
                           scalars.contains("\n") ||
                           scalars.contains("\r") ||
                           scalars.first == " " || scalars.last == " "
        guard needsQuoting else { return s }
        // Unreachable: an empty string has no trigger scalar, so the guard
        // above returns it unquoted. Both ports write an empty cell bare.
        if s.isEmpty { return "\"\"" }
        var escaped = String.UnicodeScalarView()
        let units = Array(scalars)
        var i = 0
        while i < units.count {
            let u = units[i]
            switch u {
            case "\r":
                // CRLF is one line break; a lone CR is one line break.
                escaped.append(contentsOf: "\\n".unicodeScalars)
                if i + 1 < units.count && units[i + 1] == "\n" { i += 1 }
            case "\n":
                escaped.append(contentsOf: "\\n".unicodeScalars)
            case "\"":
                escaped.append(contentsOf: "\"\"".unicodeScalars)
            default:
                escaped.append(u)
            }
            i += 1
        }
        return "\"\(String(escaped))\""
    }
}
