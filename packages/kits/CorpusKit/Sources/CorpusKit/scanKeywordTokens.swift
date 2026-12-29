// scanKeywordTokens.swift
//
// The keyword-token scan shared by `defaultKeywordTokens` and `Spanner.wordRanges`.

/// The one scan behind `defaultKeywordTokens` and `Spanner.wordRanges`: calls
/// `body` once per token, in order, with the token's UTF-8 byte range in
/// `text` and the token itself.
///
/// Each original scalar is lowercased on its own. The stdlib's
/// `String.lowercased()` concatenates every scalar's
/// `properties.lowercaseMapping` and applies no context rules, so lowering
/// scalar by scalar yields the same lowered scalars as lowering the whole
/// string first, and lets each lowered scalar be traced to the original one.
///
/// A range runs from the start of the original scalar whose lowercase gives
/// the token's first kept scalar to the end of the original scalar that
/// gives its last, so it covers original text, never lowered text.
///
/// Two ranges could share an original scalar only if one scalar's lowercase
/// held a kept scalar after a separator. The one such mapping the fixture
/// covers is U+0130 (`İ`), which lowers to `i` + U+0307; U+0307 is a
/// separator, so the token ends at `İ` and the next starts after it. The
/// fixture checks that case, not every Unicode mapping.
func scanKeywordTokens(_ text: String, _ body: (Range<Int>, String) -> Void) {
    var current = ""
    var start = 0
    var end = 0
    var offset = 0

    func visit(_ lowered: Unicode.Scalar, endingAt next: Int) {
        guard lowered.properties.isAlphabetic || lowered.value >= 0x30 && lowered.value <= 0x39 else {
            if !current.isEmpty {
                body(start..<end, current)
                current = ""
            }
            return
        }
        if current.isEmpty { start = offset }
        // Unicode case folding maps both Greek sigma forms to U+03C3.
        // Normalizing the contextual final form after lowercasing preserves
        // whole-string lowercase behavior while making the canonical token
        // bytes independent of the platform Unicode engine.
        current.unicodeScalars.append(lowered.value == 0x03C2 ? "\u{03C3}" : lowered)
        end = next
    }

    for scalar in text.unicodeScalars {
        let next = offset + UTF8.width(scalar)
        if scalar.value < 0x80 {
            let isUpper = scalar.value >= 0x41 && scalar.value <= 0x5A
            visit(isUpper ? Unicode.Scalar(UInt8(scalar.value + 0x20)) : scalar, endingAt: next)
        } else if !scalar.properties.changesWhenLowercased {
            visit(scalar, endingAt: next)
        } else {
            for lowered in scalar.properties.lowercaseMapping.unicodeScalars {
                visit(lowered, endingAt: next)
            }
        }
        offset = next
    }
    if !current.isEmpty { body(start..<end, current) }
}
