// Case-insensitive ASCII keyword match shared by the scanners.

import Foundation

// MARK: - GREETING_PREFIX_RE  (re.IGNORECASE)
// Pattern: ^\s*(?:(?:hi|hello|hey|good morning|good afternoon|good evening)
//           (?:\s+there)?[!,.\s]*|(?:thanks|thank you)(?:\s+so much)?[!,.\s]+)
// Anchored at ^.  Returns 0 or 1 match.

/// Returns `true` and advances `i` if `word` matches at `scalars[i]` using
/// Python re.IGNORECASE scalar equivalence.
func matchWordCI(
    _ scalars: [Unicode.Scalar], at i: inout Int, _ word: String
) -> Bool {
    let chars = Array(word.unicodeScalars)
    guard i + chars.count <= scalars.count else { return false }
    for (j, c) in chars.enumerated() {
        guard pyIgnoreCaseEqual(scalars[i + j], c) else { return false }
    }
    i += chars.count
    return true
}
