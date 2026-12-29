// Segmenter.swift
//
// Sentence segmentation for the deterministic linguistic pipeline.
// `sentencesByDelimiter` is the deterministic reference, identical
// on every platform. `sentences` routes to NLTokenizer on Apple
// platforms and to `sentencesByDelimiter` elsewhere.
//
// Per SPEC I-9 and B-10, the delimiter path is always available. The
// Apple path is acceleration only. It handles
// language-specific edge cases that the delimiter path does not:
// abbreviations such as "Dr.", quotation handling, and locale-aware
// boundaries.
//
// Consumers content-address chunks by (sourceID, startOffset, text).
// A platform-divergent segmentation therefore yields a superset of
// chunks under the append-only conflict policy, not conflicting writes.

import Foundation
#if canImport(NaturalLanguage)
import NaturalLanguage
#endif

public extension EideticLib {

    /// Segment text into sentences. Uses `NLTokenizer(unit:
    /// .sentence)` on Apple platforms; falls back to
    /// `sentencesByDelimiter` on non-Apple platforms.
    ///
    /// For empty input, returns the empty array. For
    /// non-empty input that yields no segments by either
    /// path, returns the entire input as a single substring
    /// so the caller always gets total coverage.
    ///
    /// - Parameter text: input string to segment.
    /// - Returns: ordered sentence substrings of `text`.
    static func sentences(_ text: String) -> [Substring] {
        if text.isEmpty { return [] }
        #if canImport(NaturalLanguage)
        let tokenizer = NLTokenizer(unit: .sentence)
        tokenizer.string = text
        var out: [Substring] = []
        tokenizer.enumerateTokens(in: text.startIndex..<text.endIndex) { range, _ in
            out.append(text[range])
            return true
        }
        return out.isEmpty ? [text[text.startIndex..<text.endIndex]] : out
        #else
        return sentencesByDelimiter(text)
        #endif
    }

    /// Deterministic delimiter-based sentence segmentation:
    /// splits on `.`, `!`, `?`, and newline while preserving
    /// the terminator at the end of each segment. This is
    /// the canonical reference path, identical across
    /// platforms.
    ///
    /// Call this directly when identical results across platforms
    /// are required. `sentences` can differ on Apple platforms.
    ///
    /// - Parameter text: input string to segment.
    /// - Returns: ordered sentence substrings of `text`.
    static func sentencesByDelimiter(_ text: String) -> [Substring] {
        if text.isEmpty { return [] }
        var out: [Substring] = []
        var lastStart = text.startIndex
        // Walk Unicode scalars, not Characters. A Character is a grapheme
        // cluster, so "\r\n" is one Character that is neither "\n" nor any
        // other delimiter, and a delimiter followed by a combining mark is
        // part of a longer Character. Rust's `segmenter::sentences` walks
        // `char`s (scalars); matching it keeps the two ports identical on
        // every input (SPEC I-9, shared vectors in segmenter_vectors.json).
        let scalars = text.unicodeScalars
        var idx = scalars.startIndex
        while idx < scalars.endIndex {
            let c = scalars[idx]
            let next = scalars.index(after: idx)
            if c == "." || c == "!" || c == "?" || c == "\n" {
                out.append(text[lastStart..<next])
                lastStart = next
            }
            idx = next
        }
        if lastStart < text.endIndex {
            out.append(text[lastStart..<text.endIndex])
        }
        return out.isEmpty ? [text[text.startIndex..<text.endIndex]] : out
    }
}
