// ServeMounts+RedactPrivateMetadata.swift
//
// The word pass that takes the path-shaped words out of a platform-log message, and the
// per-word test it runs. The Rust twin is `redact_private_metadata` in
// `apps/mootx01/rust/src/core/platform_log.rs`, with the same rules and the same output.

#if os(macOS)
extension ServeMounts {
    /// The text of a platform-log message with its private metadata taken out: the Swift twin
    /// of the Rust port's `redact_private_metadata` (`apps/mootx01/rust/src/core/platform_log.rs`),
    /// with the same rules and the same output.
    ///
    /// The message is split into words on Unicode whitespace (runs of it, and any at either
    /// end, collapse) and the words are joined with one space. A word is path-shaped, and is
    /// replaced whole by `[private-path]`, when it contains `/` or `\`, when it equals `db.key`
    /// in any ASCII case once its leading and trailing ASCII punctuation is trimmed
    /// (`` `db.key` ``, `(db.key)`, `db.key.`), or when it starts with an ASCII letter followed
    /// by `:` (a drive) once its leading ASCII punctuation is trimmed (`(c:`; the drive's own
    /// `:` is ASCII punctuation, so the end is not trimmed for this test). Any other word is
    /// kept as it is, punctuation included, with each control character (Unicode general
    /// category Cc) replaced by `_`. The replacement takes the whole word, so punctuation
    /// attached to a path (`/a/b;`, `(db.key)`) goes with it.
    ///
    /// - Parameter message: The full message, as stderr prints it.
    /// - Returns: The message with no path-shaped word left in it.
    static func redactPrivateMetadata(_ message: String) -> String {
        var words: [String] = []
        var word = String.UnicodeScalarView()
        func flush() {
            guard !word.isEmpty else { return }
            words.append(redactedWord(word))
            word = String.UnicodeScalarView()
        }
        for scalar in message.unicodeScalars {
            if scalar.properties.isWhitespace {
                flush()
            } else {
                word.append(scalar)
            }
        }
        flush()
        return words.joined(separator: " ")
    }

    /// One word of `redactPrivateMetadata`: `[private-path]` when it is path-shaped, or the word
    /// with its control characters replaced by `_`.
    private static func redactedWord(_ word: String.UnicodeScalarView) -> String {
        let scalars = Array(word)
        // The separators are tested on the whole word: `/` and `\` are ASCII punctuation, so a
        // trimmed word could lose them.
        let hasSeparator = scalars.contains { $0 == "/" || $0 == "\\" }
        // ASCII punctuation as Rust's `u8::is_ascii_punctuation` has it: `!` to `/`, `:` to
        // `@`, `[` to `` ` `` and `{` to `~`.
        func isASCIIPunctuation(_ scalar: Unicode.Scalar) -> Bool {
            switch scalar.value {
            case 0x21...0x2F, 0x3A...0x40, 0x5B...0x60, 0x7B...0x7E: return true
            default: return false
            }
        }
        let start = scalars.firstIndex { !isASCIIPunctuation($0) } ?? scalars.endIndex
        let end = (scalars.lastIndex { !isASCIIPunctuation($0) }).map { $0 + 1 } ?? start
        // `db.key` compared in ASCII case only, as Rust's `eq_ignore_ascii_case` does: a
        // non-ASCII letter never matches. Tested with the word's punctuation trimmed at both ends.
        let core = scalars[start..<max(start, end)]
        let isKeyFile = core.count == 6
            && zip(core, "db.key".unicodeScalars).allSatisfy { lhs, rhs in
                lhs == rhs || (lhs.isASCII && Character(lhs).lowercased() == String(rhs))
            }
        // Rust tests the first byte as an ASCII letter and the second byte as `:`. An ASCII
        // first byte is the whole first scalar, so that is the first two scalars here, after
        // the leading punctuation.
        let lead = scalars[start...]
        let isDrive = lead.count >= 2
            && lead[start].isASCII && lead[start].properties.isAlphabetic
            && lead[start + 1] == ":"
        if hasSeparator || isKeyFile || isDrive { return "[private-path]" }
        var kept = String.UnicodeScalarView()
        for scalar in scalars {
            kept.append(scalar.properties.generalCategory == .control ? "_" : scalar)
        }
        return String(kept)
    }
}

#endif
