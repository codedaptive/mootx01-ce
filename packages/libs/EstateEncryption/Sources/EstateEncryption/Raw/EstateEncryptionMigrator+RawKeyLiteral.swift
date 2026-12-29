extension EstateEncryptionMigrator {
    /// The quoted SQL literal `"x'<keyHex>'"` for a 32-byte raw key, which is the
    /// form `PRAGMA key` and `ATTACH ... KEY` take. This is the only place in this
    /// file that writes key hex into SQL, so the guarantee that the text is exactly
    /// 64 ASCII hex digits holds for every such statement by construction, not per
    /// call site. Anything else throws `keyFormRefusal()`, which carries no key text.
    ///
    /// The check runs on UTF-8 bytes, not `Character`s, and the length is a byte
    /// count. A fullwidth digit, an Arabic-Indic digit, or a digit followed by a
    /// combining mark is a `Character` that can look like a hex digit, but none of
    /// its bytes falls in 0-9, A-F or a-f, and a multi-byte character inflates the
    /// count without adding a hex digit. Only ASCII hex passes, so a quote, a space
    /// or a NUL cannot close the literal early or carry SQL (SPEC § 12).
    ///
    /// Empty text is refused, not mapped to nil: `openRaw` treats a missing key as
    /// `nil` and never calls this for one, so an empty string here is a bad key.
    /// The case is kept as given, because SQLCipher reads the hex case-insensitively.
    static func rawKeyLiteral(forKeyHex keyHex: String) throws -> String {
        let bytes = keyHex.utf8
        let isRawKey = bytes.count == installKeyByteCount * 2 && bytes.allSatisfy { byte in
            (byte >= 0x30 && byte <= 0x39)      // 0-9
                || (byte >= 0x41 && byte <= 0x46)   // A-F
                || (byte >= 0x61 && byte <= 0x66)   // a-f
        }
        guard isRawKey else { throw keyFormRefusal() }
        return "\"x'\(keyHex)'\""
    }

    /// The refusal for a key that is not a 32-byte raw key. `rawKeyLiteral(forKeyHex:)`
    /// gives it for key text that is not 64 ASCII hex digits, so `openRaw` and the
    /// export refuse with the same error. The detail is fixed, so the error never
    /// carries the key.
    private static func keyFormRefusal() -> MigrationError {
        sqliteError(step: "keying", detail: "the key is not a 32-byte raw key")
    }
}
