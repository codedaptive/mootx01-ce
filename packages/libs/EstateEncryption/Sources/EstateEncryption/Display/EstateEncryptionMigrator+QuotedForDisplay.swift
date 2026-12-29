extension EstateEncryptionMigrator {
    /// One entry of a list joined into display text (R-67): `escapedForDisplay`
    /// of `text`, with every `"` written `\"`, the whole wrapped in `"`. A space
    /// or `=` inside the entry is then never ambiguous with the separators around
    /// it. The escapes that can appear are `\\`, `\"` and `\u{XXXX}`, each with
    /// one reading, so two different inputs never quote to the same text. The
    /// quote is applied after the escape, so the `\` it writes is not escaped
    /// again.
    public static func quotedForDisplay(_ text: String) -> String {
        var quoted = "\""
        for scalar in escapedForDisplay(text).unicodeScalars {
            if scalar == "\"" {
                quoted += "\\\""
            } else {
                quoted.unicodeScalars.append(scalar)
            }
        }
        return quoted + "\""
    }
}
