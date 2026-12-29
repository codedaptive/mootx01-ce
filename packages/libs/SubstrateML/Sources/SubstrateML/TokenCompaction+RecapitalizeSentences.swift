// TokenCompaction+RecapitalizeSentences.swift
//
// Sentence recapitalization of `TokenCompaction` (TokenCompaction.swift).

import Foundation

extension TokenCompaction {
    /// Uppercase the character at each sentence start IF it is an ASCII
    /// lowercase letter — the repair for casing that article drops expose
    /// ("the plan works." → "plan works." → "Plan works."). A sentence
    /// start is the beginning of the string, or the first non-whitespace
    /// character after a sentence terminator. A terminator is ".", "!",
    /// or "?" followed by whitespace/end — but NOT a dot inside an
    /// ellipsis ("wait... done" does not start a new sentence) and NOT a
    /// dot inside a number ("3.5"). A boundary whose first character is
    /// not a lowercase ASCII letter (a quote, a digit, an entity already
    /// capitalized) is left untouched. ASCII-only case arithmetic: no locale.
    static func recapitalizeSentences(_ text: String) -> String {
        var scalars = Array(text.unicodeScalars)
        var atSentenceStart = true
        for i in 0..<scalars.count {
            let s = scalars[i]
            let isWhitespace = s == " " || s == "\t" || s == "\n" || s == "\r"
            if atSentenceStart && !isWhitespace {
                if s.value >= 97 && s.value <= 122 { // a-z
                    scalars[i] = Unicode.Scalar(s.value - 32)! // → A-Z
                }
                atSentenceStart = false
            }
            // Terminator detection with look-around: ".", "!", "?" ends a
            // sentence only when followed by whitespace or end-of-string,
            // and a "." preceded by another "." is an ellipsis member,
            // not a terminator.
            if s == "." || s == "!" || s == "?" {
                let followedByBreak = i + 1 == scalars.count
                    || scalars[i + 1] == " " || scalars[i + 1] == "\t"
                    || scalars[i + 1] == "\n" || scalars[i + 1] == "\r"
                let ellipsisMember = s == "." && i > 0 && scalars[i - 1] == "."
                if followedByBreak && !ellipsisMember {
                    atSentenceStart = true
                }
            }
        }
        var out = String.UnicodeScalarView()
        for s in scalars { out.append(s) }
        return String(out)
    }
}
