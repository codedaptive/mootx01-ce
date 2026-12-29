// WordPieceTokenizer+BasicTokens.swift
//
// The reference BERT normalizer and pre-tokenizer of `WordPieceTokenizer`
// and the Unicode 9.0 scalar classes it reads.

import Foundation
import CorpusKit

extension WordPieceTokenizer {

    // MARK: - Basic tokenisation

    /// The reference normalizer and pre-tokenizer (steps 1-5 of the header of
    /// `WordPieceTokenizer.swift`): clean, isolate CJK, strip accents, lowercase, then split on
    /// whitespace with punctuation isolated as single-scalar tokens.
    static func basicTokens(_ text: String) -> [String] {
        // Steps 1 and 2 run on the original scalars, before any decomposition,
        // as the crate's clean_text and handle_chinese_chars do.
        var cleaned = String.UnicodeScalarView()
        for scalar in text.unicodeScalars {
            if scalar.value == 0 || scalar.value == 0xFFFD || isControl(scalar) { continue }
            if isWhitespace(scalar) {
                cleaned.append(" ")
            } else if isCJK(scalar) {
                cleaned.append(" ")
                cleaned.append(scalar)
                cleaned.append(" ")
            } else {
                cleaned.append(scalar)
            }
        }
        // Steps 3 and 4: accents are stripped BEFORE lowercasing, the crate's
        // order; a lowercase mapping that emits a combining mark keeps it.
        var normalized = String.UnicodeScalarView()
        for scalar in String(cleaned).decomposedStringWithCanonicalMapping.unicodeScalars {
            if referenceCategory(scalar) == .nonspacingMark { continue }
            normalized.append(contentsOf: scalar.properties.lowercaseMapping.unicodeScalars)
        }
        // Step 5: split on whitespace; each punctuation scalar becomes its own token.
        var tokens: [String] = []
        var current = ""
        func flush() {
            if !current.isEmpty { tokens.append(current); current = "" }
        }
        for scalar in normalized {
            if scalar.properties.isWhitespace {
                flush()
            } else if isPunctuation(scalar) {
                flush()
                tokens.append(String(scalar))
            } else {
                current.unicodeScalars.append(scalar)
            }
        }
        flush()
        return tokens
    }

    /// The general category as the reference reads it: from Unicode 9.0
    /// tables. A scalar assigned after 9.0 (or unassigned) has no category
    /// there, so it is never a control, a nonspacing mark or punctuation to
    /// the crate, and `nil` here keeps it out of all three.
    static func referenceCategory(_ scalar: Unicode.Scalar) -> Unicode.GeneralCategory? {
        guard let age = scalar.properties.age, (age.major, age.minor) <= (9, 0) else { return nil }
        return scalar.properties.generalCategory
    }

    /// Reference `is_control`: Cc, Cf or Co, except tab, newline and CR,
    /// which are whitespace. Unassigned (Cn) scalars are kept, as in the crate.
    static func isControl(_ scalar: Unicode.Scalar) -> Bool {
        if scalar == "\t" || scalar == "\n" || scalar == "\r" { return false }
        switch referenceCategory(scalar) {
        case .control, .format, .privateUse: return true
        default: return false
        }
    }

    /// Reference `is_whitespace`: tab, newline, CR, or the White_Space property.
    static func isWhitespace(_ scalar: Unicode.Scalar) -> Bool {
        scalar == "\t" || scalar == "\n" || scalar == "\r" || scalar.properties.isWhitespace
    }

    /// Reference `is_bert_punc`: ASCII punctuation (the four ASCII symbol
    /// ranges, which Unicode partly classes as symbols) or general category P*.
    static func isPunctuation(_ scalar: Unicode.Scalar) -> Bool {
        let v = scalar.value
        if (33...47).contains(v) || (58...64).contains(v) || (91...96).contains(v) || (123...126).contains(v) {
            return true
        }
        switch referenceCategory(scalar) {
        case .connectorPunctuation, .dashPunctuation, .openPunctuation, .closePunctuation,
             .initialPunctuation, .finalPunctuation, .otherPunctuation:
            return true
        default:
            return false
        }
    }

    /// Reference `is_chinese_char` ranges, copied from the crate as it ships.
    /// Its fifth range starts at 0x2B920, not at 0x2B820 where CJK Extension E
    /// begins, so U+2B820-U+2B91F are ordinary letters to the reference and
    /// are not isolated here either.
    static func isCJK(_ scalar: Unicode.Scalar) -> Bool {
        let v = scalar.value
        return (0x4E00...0x9FFF).contains(v) || (0x3400...0x4DBF).contains(v)
            || (0x20000...0x2A6DF).contains(v) || (0x2A700...0x2B73F).contains(v)
            || (0x2B740...0x2B81F).contains(v) || (0x2B920...0x2CEAF).contains(v)
            || (0xF900...0xFAFF).contains(v) || (0x2F800...0x2FA1F).contains(v)
    }
}
