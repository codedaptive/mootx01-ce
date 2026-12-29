// SubSpanScoring.swift
//
// Transient sub-span max-cosine scoring.
//
// Exposes a bounded, on-the-fly scoring pass over a candidate content set:
// each candidate's effectiveDenseText is segmented into token-window sub-spans,
// each sub-span is embedded via the caller's provider, and the max cosine
// similarity against the query embedding is returned per candidate.
//
// DESIGN INVARIANTS:
//   - Zero persistence: sub-span vectors are computed and DISCARDED immediately.
//   - Compute is bounded by the `SubSpanBudget`, not by the candidate set or
//     the corpus: the per-record byte cap bounds the windows one record can
//     produce and the aggregate window budget bounds the `embedFloat` calls
//     one scoring call can make. Candidates are visited in the caller's
//     order, so the caller decides which candidates the budget reaches
//     first; the candidates the budget leaves without a window are reported
//     as `unscoredIDs` and keep their stored signals.
//   - Segmentation is deterministic and cross-port identical: the alphanumeric-
//     run token-window rule mirrors the standalone-passages `PassageProduction`
//     algorithm (same scalar classification, same sliding window arithmetic).
//     The byte cap cuts at the same scalar boundary, and the candidates are walked
//     in a fixed order, so the same budget truncates the same candidates.
//   - Cosine similarity is computed inline (no SynapseKit dependency):
//     pure IEEE-754 arithmetic — same result cross-port within a config.
//   - A candidate absent from the source, a provider that returns an empty
//     float vector, or a text with no tokens is scored 0.0 (safe neutral value).
//
// CONFORMANCE CONTRACT:
//   Sub-span range production for any given (text, windowTokens, overlapTokens)
//   must produce bit-identical UTF-8 byte ranges in Swift and Rust on the same
//   input. The cosineSimilarity formula is NOT four-way bit-identical (float
//   arithmetic is reproducible-within-config, not universally bit-exact), but
//   the SEGMENT TEXT passed to the provider is identical, so provider-identical
//   scores result.
//
// See also:
//   - CorpusContentEngine.scoreSubSpans(query:candidateIDs:budget:) — the
//     actor-level surface that wires this module to the engine's source and
//     default provider.
//   - GLK RecallDirector step 5.8 — the caller that scores the candidate pool.

import Foundation

// MARK: - SubSpanScoring

/// Transient sub-span max-cosine scoring capability.
///
/// `SubSpanScoring` is a CorpusKit SDK primitive: any `CorpusContentSource`
/// implementation (standalone `CorpusDocumentStore` or GLK's LocusKit-backed
/// adapter) feeds it identically. GLK's RecallDirector calls it on
/// `CorpusContentEngine.scoreSubSpans`, but SDK consumers may call
/// `SubSpanScoring.score(query:candidateIDs:source:provider:)` directly.
public enum SubSpanScoring {

    // MARK: - Window parameters

    /// Default token window size for sub-span segmentation.
    ///
    /// 32 tokens covers roughly 20–40 words — a typical sentence or short
    /// paragraph. Short texts (< windowTokens tokens) produce a single span
    /// spanning the whole text; long texts get a sliding window.
    public static let defaultWindowTokens = 32

    /// Default token overlap between adjacent windows.
    ///
    /// 8-token overlap ensures context at window boundaries is not lost.
    public static let defaultOverlapTokens = 8

    /// The longest prefix of `text` that is at most `maxBytes` UTF-8 bytes long
    /// and ends on a scalar boundary. Both ports step
    /// back from the cap to the nearest boundary, so the same bytes reach the
    /// segmenter.
    public static func cappedText(_ text: String, maxBytes: Int) -> String {
        guard text.utf8.count > maxBytes else { return text }
        var bytes = 0
        var end = text.unicodeScalars.startIndex
        for scalar in text.unicodeScalars {
            let width = scalar.utf8.count
            if bytes + width > maxBytes { break }
            bytes += width
            end = text.unicodeScalars.index(after: end)
        }
        return String(text.unicodeScalars[text.unicodeScalars.startIndex..<end])
    }
}
