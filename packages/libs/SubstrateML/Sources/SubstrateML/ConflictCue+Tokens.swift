// ConflictCue+Tokens.swift
//
// Tokenizing and cue detection of `ConflictCue` (ConflictCue.swift).

import Foundation

extension ConflictCue {
    /// Tokenize per the contract: lowercase; maximal runs of
    /// [a-z0-9.]; trim leading/trailing '.'; drop empties.
    ///
    /// Iterates at the Unicode SCALAR level (not grapheme cluster) so that
    /// a character like U+0130 İ — which lowercases to "i" + U+0307
    /// (combining dot above) — does not swallow the combining mark into
    /// an ASCII token.
    static func tokenize(_ s: String) -> [String] {
        var tokens: [String] = []
        var current = ""
        // REQUIRED: locale-independent lowercased(). lowercased(with: Locale.current) maps I to ı in Turkish/Azeri and breaks determinism. Never change.
        for scalar in s.lowercased().unicodeScalars {
            let v = scalar.value
            // ASCII lowercase a–z (0x61–0x7A), digits 0–9 (0x30–0x39), dot (0x2E).
            if (v >= 97 && v <= 122) || (v >= 48 && v <= 57) || v == 46 {
                current.append(Character(scalar))
            } else if !current.isEmpty {
                tokens.append(current)
                current = ""
            }
        }
        if !current.isEmpty { tokens.append(current) }
        return tokens.compactMap { raw in
            var t = Substring(raw)
            while t.first == "." { t = t.dropFirst() }
            while t.last == "." { t = t.dropLast() }
            return t.isEmpty ? nil : String(t)
        }
    }

    /// Count negation cues in a token stream (standalone tokens plus
    /// bigrams). A bigram consumes its tokens so "no longer" counts once
    /// and the bare "longer" never counts.
    static func negationCount(_ tokens: [String]) -> Int {
        var count = 0
        var i = 0
        while i < tokens.count {
            if i + 1 < tokens.count,
               negationBigrams.contains("\(tokens[i]) \(tokens[i + 1])") {
                count += 1
                i += 2
                continue
            }
            if negationTokens.contains(tokens[i]) { count += 1 }
            i += 1
        }
        return count
    }

    /// True when the token stream carries a revision marker (standalone
    /// or bigram).
    static func hasMarker(_ tokens: [String]) -> Bool {
        var i = 0
        while i < tokens.count {
            if i + 1 < tokens.count,
               markerBigrams.contains("\(tokens[i]) \(tokens[i + 1])") {
                return true
            }
            if markerTokens.contains(tokens[i]) { return true }
            i += 1
        }
        return false
    }

    /// Remove negation cues from a token stream so the underlying-claim
    /// similarity is measured without the negation itself dragging it
    /// down (a bigram removes both of its tokens).
    static func stripNegation(_ tokens: [String]) -> [String] {
        var out: [String] = []
        var i = 0
        while i < tokens.count {
            if i + 1 < tokens.count,
               negationBigrams.contains("\(tokens[i]) \(tokens[i + 1])") {
                i += 2
                continue
            }
            if negationTokens.contains(tokens[i]) {
                i += 1
                continue
            }
            out.append(tokens[i])
            i += 1
        }
        return out
    }
}
