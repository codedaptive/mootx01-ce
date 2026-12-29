// MemPalaceChromaAdapter.canonicalISO8601(fromMemPalace:) — MemPalace timestamp normalization.

extension MemPalaceChromaAdapter {

    /// Normalize a MemPalace timestamp to LocusKit's canonical ISO8601
    /// form (`YYYY-MM-DDTHH:MM:SS.fffZ`), or nil when the string is not a
    /// recognizable UTC instant (the verbatim value stays in frontmatter
    /// regardless, so nil loses nothing).
    ///
    /// MemPalace writes four shapes, all UTC:
    ///   - `"2026-05-08T04:27:12.542283"` — naive microseconds (`filed_at`)
    ///   - `"2026-05-29T08:38:47.205501+00:00"` — explicit UTC offset
    ///     (tunnel `created_at`)
    ///   - `"2026-04-28 02:48:07"` — SQLite `CURRENT_TIMESTAMP` (KG rows)
    ///   - `"2026-05-08"` — date-only (diary `date`)
    ///
    /// This is a PURE STRING transform (truncate/pad the fraction to
    /// milliseconds, naive == UTC, `T00:00:00.000Z` for date-only) — no
    /// date library — so the Swift and Rust ports are trivially
    /// byte-identical. A non-UTC offset returns nil rather than doing
    /// timezone arithmetic two runtimes might disagree on.
    static func canonicalISO8601(fromMemPalace raw: String) -> String? {
        var chars = Array(raw.utf8).map { Character(UnicodeScalar($0)) }

        func isDigit(_ c: Character) -> Bool { c.isASCII && c.isNumber }

        // Date-only: "YYYY-MM-DD".
        if chars.count == 10 {
            guard chars[4] == "-", chars[7] == "-",
                  [0, 1, 2, 3, 5, 6, 8, 9].allSatisfy({ isDigit(chars[$0]) })
            else { return nil }
            return String(chars) + "T00:00:00.000Z"
        }

        guard chars.count >= 19 else { return nil }

        // SQLite CURRENT_TIMESTAMP separator: " " → "T".
        if chars[10] == " " { chars[10] = "T" }

        // Strip a UTC suffix; reject any other offset (no tz arithmetic).
        if chars.last == "Z" {
            chars.removeLast()
        } else if chars.count >= 25, String(chars.suffix(6)) == "+00:00" {
            chars.removeLast(6)
        } else if chars.count > 19, chars[19...].contains(where: { $0 == "+" }) {
            return nil
        } else if chars.count > 19, chars[19...].contains(where: { $0 == "-" }) {
            return nil
        }

        // Validate the 19-char date-time prefix.
        guard chars.count >= 19,
              chars[4] == "-", chars[7] == "-", chars[10] == "T",
              chars[13] == ":", chars[16] == ":",
              [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
                  .allSatisfy({ isDigit(chars[$0]) })
        else { return nil }

        // Fraction: absent → ".000"; present → digits truncated/padded to
        // milliseconds (canonical `.withFractionalSeconds` is 3 digits).
        var fraction = "000"
        if chars.count > 19 {
            guard chars[19] == "." else { return nil }
            let digits = chars.dropFirst(20)
            guard !digits.isEmpty, digits.allSatisfy(isDigit) else { return nil }
            fraction = String((Array(digits) + ["0", "0", "0"]).prefix(3))
        }
        return String(chars.prefix(19)) + "." + fraction + "Z"
    }
}
