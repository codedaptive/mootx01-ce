// SubSpanScoring+Segmentation.swift
//
// `SubSpanScoring.subSpanRanges`: the cross-port token-window segmenter.

import Foundation

extension SubSpanScoring {

    // MARK: - Segmentation (cross-port identical)

    /// Deterministic alphanumeric-run token-window sub-span ranges over UTF-8 text.
    ///
    /// Token boundaries follow the alphanumeric-run rule: a token is a maximal
    /// contiguous run of scalars that are either Unicode-alphabetic OR ASCII
    /// digits (U+0030–U+0039). The rule is identical to `defaultKeywordTokens`
    /// (CorpusDefaultTokenizer) and to `PassageProduction.passageRanges` in the
    /// standalone-passages feature — the same well-tested cross-port boundary.
    ///
    /// Each window spans from the UTF-8 start byte of its first token through
    /// the UTF-8 end byte of its last token. Adjacent windows overlap by
    /// `overlapTokens` tokens. A text shorter than one full window produces a
    /// single range covering all of its tokens.
    ///
    /// **Cross-port contract:** given identical (text, windowTokens, overlapTokens),
    /// both ports return the same (start, length) pairs. The scalar predicate, the
    /// window/stride arithmetic, and the UTF-8 byte-offset calculation are fixed.
    ///
    /// Exposed `internal` so tests can verify the ranges directly. Callers outside
    /// the module use `score(query:candidateIDs:source:provider:)`.
    ///
    /// - Parameters:
    ///   - text: Source text (UTF-8 encoded; Swift String is always valid UTF-8).
    ///   - windowTokens: Token count per window. Clamped to at least 1.
    ///   - overlapTokens: Token overlap between adjacent windows.
    ///     Clamped to [0, windowTokens − 1].
    /// - Returns: UTF-8 byte-offset ranges `(utf8Start: Int, utf8Length: Int)`.
    ///   Empty when `text` contains no alphanumeric tokens.
    static func subSpanRanges(
        text: String,
        windowTokens: Int,
        overlapTokens: Int
    ) -> [(utf8Start: Int, utf8Length: Int)] {
        let window = max(1, windowTokens)
        let overlap = max(0, min(overlapTokens, window - 1))
        let stride = window - overlap

        // Extract alphanumeric-run token byte ranges.
        // Each token = (startByte: Int, endByte: Int) — half-open [start, end).
        var tokenRanges: [(start: Int, end: Int)] = []
        var offset = 0
        var runStart: Int? = nil
        for scalar in text.unicodeScalars {
            let width = scalar.utf8.count
            let isToken = scalar.properties.isAlphabetic
                || (scalar.value >= 0x30 && scalar.value <= 0x39)
            if isToken {
                if runStart == nil { runStart = offset }
            } else if let start = runStart {
                tokenRanges.append((start, offset))
                runStart = nil
            }
            offset += width
        }
        if let start = runStart { tokenRanges.append((start, offset)) }

        guard !tokenRanges.isEmpty else { return [] }

        // Build sliding token windows.
        var out: [(utf8Start: Int, utf8Length: Int)] = []
        var index = 0
        while index < tokenRanges.count {
            let windowEnd = min(index + window, tokenRanges.count)
            let first = tokenRanges[index]
            let last = tokenRanges[windowEnd - 1]
            out.append((utf8Start: first.start, utf8Length: last.end - first.start))
            if windowEnd == tokenRanges.count { break }
            index += stride
        }
        return out
    }
}
