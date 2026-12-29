extension EstateEncryptionMigrator {
    /// Escape a path for embedding in a single-quoted SQL string literal:
    /// wrapped in `'` with every embedded `'` doubled.
    public static func sqlQuoted(_ path: String) -> String {
        "'" + doublingEvery(Unicode.Scalar(0x27), in: path) + "'"
    }

    /// `text` with every `quote` scalar written twice, compared scalar by
    /// scalar. Not `replacingOccurrences`: it compares Characters, so a quote
    /// that a following combining mark (U+0301) joins into one Character is not
    /// matched, and the literal would close early. SQLite reads bytes, and Rust's
    /// `str::replace` doubles every quote byte; this matches it.
    static func doublingEvery(_ quote: Unicode.Scalar, in text: String) -> String {
        var out = String.UnicodeScalarView()
        for scalar in text.unicodeScalars {
            out.append(scalar)
            if scalar == quote { out.append(scalar) }
        }
        return String(out)
    }
}
