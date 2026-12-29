import Foundation

extension ObsidianAdapter {
    /// Emit a YAML scalar that safely contains `value` within its own
    /// frontmatter key — no matter what characters the value carries.
    ///
    /// ## Why this matters (frontmatter injection)
    ///
    /// VaultKit emits frontmatter like `room: <value>`. If `value` is
    /// attacker-influenced (e.g. a room/wing name that contains a newline
    /// followed by `moot_id: evil-uuid`), a bare scalar emission would forge
    /// an additional structural frontmatter key. Wrapping the value in a
    /// double-quoted YAML scalar prevents the escape — the newline becomes
    /// `\n` inside the quotes and is read back as a literal newline character,
    /// not as a new frontmatter key.
    ///
    /// ## Quoting rules
    ///
    /// A value is emitted bare when it contains ONLY printable ASCII
    /// characters that are safe as YAML unquoted scalars (no newlines,
    /// no colon-space, no leading/trailing whitespace, no YAML indicator
    /// characters). All other values are wrapped in double quotes with
    /// only the minimal escaping required by the YAML 1.1 spec:
    ///   - `"` → `\"`
    ///   - `\` → `\\`
    ///   - LF (U+000A) → `\n`
    ///   - CR (U+000D) → `\r`
    ///   - TAB (U+0009) → `\t`
    ///   - Other control characters (U+0000–U+001F, U+007F) → `\uXXXX`
    ///
    /// Legitimate values (e.g. a room name "User Canon/Notes") round-trip
    /// verbatim: the quoted form reads back as exactly the original string
    /// via `splitFrontmatter`'s `key: value` parser, which strips one
    /// level of outer double-quotes when it sees them.
    static func yamlScalarQuote(_ value: String) -> String {
        // Fast path: check whether the value can be emitted as a bare scalar.
        // Bare is safe when the value is non-empty, starts and ends with a
        // non-whitespace printable ASCII character, and contains none of the
        // YAML indicator characters that could change parse semantics.
        let needsQuoting = value.isEmpty
            || value.unicodeScalars.contains(where: yamlNeedsQuoting)
            || value.first.map(\.isWhitespace) == true
            || value.last.map(\.isWhitespace) == true
        guard needsQuoting else { return value }

        // Double-quoted form: wrap and escape minimally.
        var out = "\""
        for scalar in value.unicodeScalars {
            switch scalar {
            case "\\":    out += "\\\\"
            case "\"":    out += "\\\""
            case "\n":    out += "\\n"
            case "\r":    out += "\\r"
            case "\t":    out += "\\t"
            default:
                if scalar.value < 0x20 || scalar.value == 0x7F {
                    out += String(format: "\\u%04x", scalar.value)
                } else {
                    out.unicodeScalars.append(scalar)
                }
            }
        }
        out += "\""
        return out
    }

    /// Returns `true` when a Unicode scalar must cause the surrounding YAML
    /// value to be quoted. Covers:
    ///   - Control characters including newlines (injection vector).
    ///   - YAML indicator characters that alter bare-scalar semantics
    ///     (`#`, `:`, `{`, `}`, `[`, `]`, `|`, `>`, `!`, `&`, `*`).
    ///   - Leading/trailing whitespace is checked separately on the full string.
    private static func yamlNeedsQuoting(_ s: Unicode.Scalar) -> Bool {
        // Control characters (U+0000–U+001F, U+007F).
        if s.value < 0x20 || s.value == 0x7F { return true }
        // YAML indicator characters that are not safe in bare scalars.
        // A colon followed by space is the key-value separator; we conservatively
        // quote any value containing a colon so embedded `: ` patterns cannot
        // be misread as new frontmatter keys by a lenient YAML parser.
        switch s {
        case ":", "#", "{", "}", "[", "]", "|", ">", "!", "&", "*", "'", "\"", "%", "@", "`":
            return true
        default:
            return false
        }
    }
}
