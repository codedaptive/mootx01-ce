// TokenCompaction+NormalizeUnicodePunctuation.swift
//
// Punctuation normalization of `TokenCompaction` (TokenCompaction.swift).

import Foundation

extension TokenCompaction {
    // MARK: - Internals

    /// Fixed decorative-Unicode → ASCII map (rule 4). Only unambiguous
    /// typographic variants are mapped; everything else passes through.
    static func normalizeUnicodePunctuation(_ text: String) -> String {
        var out = String()
        out.reserveCapacity(text.count)
        for ch in text {
            switch ch {
            case "\u{2018}", "\u{2019}", "\u{201B}": out.append("'")
            case "\u{201C}", "\u{201D}", "\u{201F}": out.append("\"")
            case "\u{2013}", "\u{2014}", "\u{2015}": out.append("-")
            case "\u{2026}": out.append("...")
            case "\u{00A0}", "\u{2007}", "\u{202F}": out.append(" ")
            default: out.append(ch)
            }
        }
        return out
    }
}
