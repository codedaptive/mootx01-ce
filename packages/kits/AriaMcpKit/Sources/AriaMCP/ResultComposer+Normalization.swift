import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - Value normalization (§11.1 rule 1)

    /// Normalize a field value for use in S1/S2/S4/S5 rows:
    ///   - embedded CR, LF and CRLF → single space
    ///   - runs of Unicode White_Space → one space (trim leading/trailing)
    ///   - literal U+00B7 middle-dot → '-' (prevents separator injection)
    ///
    /// Every decision is made per Unicode scalar, so a line break or space
    /// followed by a combining mark is still normalized. S6 tabular values are
    /// EXEMPT from this normalization — they use the S6 quoter (`s6QuoteIfNeeded`) instead.
    public static func normalizeValue(_ raw: String) -> String {
        // U+00B7 becomes '-' before the whitespace collapse. The collapse
        // also turns CR and LF into spaces, because both are White_Space.
        let dashed = ScalarText.mapScalars(raw) { u in
            u == "\u{00B7}" ? "-" : String(Character(u))
        }
        return ScalarText.collapsingWhitespace(dashed)
    }

    // MARK: - First-sentence truncation (§11.1 rule 3)

    /// Normalize the value (`normalizeValue`), keep it through the first
    /// '.', '!' or '?' whose next Unicode scalar is U+0020 or which is the
    /// last scalar (the whole value when there is none), cap it at 120
    /// grapheme clusters with no ellipsis, and drop a final U+0020 scalar
    /// the cap leaves behind.
    ///
    /// The terminator test and the final-space drop run on scalars, not
    /// Characters, so a terminator followed by a combining mark does not end
    /// the sentence and both ports decide every input alike. Dropping the
    /// final space keeps the value trimmed as `normalizeValue` leaves it, so
    /// applying the function to its own output changes nothing.
    public static func truncateFirstSentence(_ raw: String) -> String {
        let scalars = normalizeValue(raw).unicodeScalars
        var end = scalars.endIndex
        var index = scalars.startIndex
        while index < scalars.endIndex {
            let next = scalars.index(after: index)
            if "!.?".unicodeScalars.contains(scalars[index]), next == scalars.endIndex || scalars[next] == " " {
                end = next
                break
            }
            index = next
        }
        var capped = String(String(scalars[..<end]).prefix(120))
        if capped.unicodeScalars.last == " " { capped.unicodeScalars.removeLast() }
        return capped
    }
}
