// MARK: - Per-scalar text helpers

/// Per-scalar text operations for the S6 quoter, the vault and dataset CSV
/// paths, and the manifest path guard.
///
/// Swift's String operations work on Characters (extended grapheme clusters).
/// A quote, comma, space, CR or LF followed by a combining mark (U+0301) or a
/// variation selector (U+FE0F) forms one Character with it, so `contains`,
/// `hasPrefix`, `replacingOccurrences` and `Array(_:)` over a String do not
/// see the delimiter. The Rust port decides these on `char`s, so every
/// decision made through this type is made on Unicode scalars.
///
/// Whitespace means Unicode White_Space (`Unicode.Scalar.Properties.isWhitespace`),
/// the set Rust's `char::is_whitespace` and `str::trim` use. `CharacterSet.whitespaces`
/// does not include U+0085, U+000B, U+000C, U+2028 or U+2029.
enum ScalarText {

    /// Replace each Unicode scalar of `s` with the text `transform` returns for it.
    static func mapScalars(_ s: String, _ transform: (Unicode.Scalar) -> String) -> String {
        var out = ""
        for u in s.unicodeScalars {
            out += transform(u)
        }
        return out
    }

    /// Double every occurrence of `quote`, the RFC 4180 escape for a quote inside a quoted field.
    static func doubling(_ quote: Unicode.Scalar, in s: String) -> String {
        var out = String.UnicodeScalarView()
        for u in s.unicodeScalars {
            out.append(u)
            if u == quote { out.append(u) }
        }
        return String(out)
    }

    /// True when `sequence` occurs in `s` as a contiguous run of scalars.
    static func contains(_ s: String, sequence: String) -> Bool {
        let haystack = Array(s.unicodeScalars)
        let needle = Array(sequence.unicodeScalars)
        guard !needle.isEmpty else { return true }
        guard haystack.count >= needle.count else { return false }
        for start in 0...(haystack.count - needle.count)
        where haystack[start..<(start + needle.count)].elementsEqual(needle) {
            return true
        }
        return false
    }

    /// Trim leading and trailing White_Space scalars.
    static func trimmingWhitespace(_ s: String) -> String {
        let scalars = s.unicodeScalars
        guard let first = scalars.firstIndex(where: { !$0.properties.isWhitespace }),
              let last = scalars.lastIndex(where: { !$0.properties.isWhitespace }) else {
            return ""
        }
        return String(String.UnicodeScalarView(scalars[first...last]))
    }

    /// Replace every run of White_Space scalars with one U+0020 and trim both ends.
    static func collapsingWhitespace(_ s: String) -> String {
        var out = String.UnicodeScalarView()
        var pendingSpace = false
        for u in s.unicodeScalars {
            if u.properties.isWhitespace {
                pendingSpace = true
                continue
            }
            if pendingSpace && !out.isEmpty { out.append(" ") }
            pendingSpace = false
            out.append(u)
        }
        return String(out)
    }
}
