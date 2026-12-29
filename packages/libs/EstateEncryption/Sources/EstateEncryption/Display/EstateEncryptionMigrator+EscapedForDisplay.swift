import Foundation

extension EstateEncryptionMigrator {
    /// The display form of text read from an estate file (table names, index
    /// names, schema objects). A backslash doubles. Each scalar in the escape
    /// set becomes `\u{XXXX}`, with four uppercase hex digits. The set is the
    /// C0 controls (U+0000 through U+001F), DEL and the C1 controls (U+007F
    /// through U+009F), the Arabic letter mark (U+061C), the left-to-right and
    /// right-to-left marks (U+200E, U+200F), the line and paragraph separators
    /// (U+2028, U+2029), the bidi embeddings and overrides (U+202A through
    /// U+202E) and the bidi isolates (U+2066 through U+2069). The separators
    /// are escaped because they break a line exactly as `\n` does. Every other
    /// scalar is copied unchanged, so printable non-ASCII text reads the same.
    ///
    /// Doubling the backslash keeps the escape injective: the literal text
    /// `\u{001B}` comes back as `\\u{001B}`, which no escaped control produces.
    ///
    /// Applied once, where text enters an error (`sqliteError`, or the step of
    /// `sqliteErrorEscapedDetail`) or a name list is formatted: `quotedForDisplay`
    /// applies it to each entry of `tableCountsDescription`, the schema lists and
    /// `integrityFindingsDescription`. `description` renders stored text as it
    /// is, so nothing is escaped twice.
    public static func escapedForDisplay(_ text: String) -> String {
        var escaped = ""
        for scalar in text.unicodeScalars {
            if scalar == "\\" {
                escaped += "\\\\"
            } else if isEscapedInDisplay(scalar) {
                escaped += "\\u{" + String(format: "%04X", scalar.value) + "}"
            } else {
                escaped.unicodeScalars.append(scalar)
            }
        }
        return escaped
    }
}
