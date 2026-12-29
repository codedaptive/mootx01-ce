// GLKResultsPackager.swift
//
// Post-recall, pre-presentation packager for the adaptive answer+pile surface.
//
// Consumes a GLKRecallResult and an optional pre-composed answer text
// (supplied by the AriaMcpKit layer via GroundedSynthesis) and produces a
// GLKPackagedResult that AriaMcpKit serializes into the MCP response.
//
// ## Design constraints
//
// - GLKResultsPackager lives in GeniusLocusKit; it does NOT call
//   GroundedSynthesis (that type is in CognitionKit, above this layer).
//   The answer text is injected by the caller.
// - All signals (m1–m4) are computed deterministically from the supplied
//   GLKRecallResult and answer text — no additional substrate reads.
// - answer:"never" is the default. When the packager is called with .never
//   it returns a rowsOnly result with every hit; the caller renders it unchanged.
// - Thresholds are read from RecallTuningManifest (the existing manifest-key
//   family) so the quality optimizer owns them.
//
// ## Response levels (spec §3)
//
//   L0 — answer only: answer_text, citation ids, confidence, result_count.
//   L1 — answer + dense pile: L0 block plus rows.
//   rowsOnly — rows only, no answer block (WEAK gate or answer:"never").
//
// ## Confidence gate (spec §4)
//
//   Signals (all from GLKRecallResult; no new retrieval):
//     m1 top-margin          = (score[0] − score[1]) / max(score[0], ε)
//     m2 lane agreement      = normalised Spearman footrule agreement between
//                              the lexical and span order of span-scored hits
//                              in hits.prefix(10)
//     m3 span spread         = population std deviation of span cosines over
//                              the span-scored hits in hits.prefix(10)
//     m4 containment         = word-boundary containment of answer text in
//                              top citation content (true = contained)
//
//   Gate:
//     CONFIDENT  iff m1 ≥ t1 AND m2 ≥ t2 AND m4 = true
//     WEAK       iff m1 < t1' OR  m3 < t3'
//     else INTERMEDIATE
//
// ## Row cutoff by score cliff (spec §6)
//
//   Include rows until score(i) − score(i+1) ≥ c × (score(1) − score(k)),
//   bounded by [k_min, k_max]. Flat curves send more rows; cliffed curves
//   stop early.

import Foundation
import LocusKit

/// Post-recall, pre-presentation packager.
///
/// Consumes a `GLKRecallResult`, an optional pre-composed answer text (supplied
/// by the caller — this packager does not call GroundedSynthesis directly), and
/// the thresholds from the `recall_tuning` manifest. Returns a `GLKPackagedResult`
/// that the MCP serialization layer renders into the final response.
///
/// ## One-seam guarantee
///
/// Every consumer of the recall surface (moot_memory_search, moot_synthesize,
/// and future recipe tools) routes through this type. The gate and cutoff logic
/// live here once; callers provide the answer text but never re-implement the
/// gate.
///
/// ## Determinism
///
/// All computations are deterministic given the same `GLKRecallResult` and
/// `composedAnswer`. No Date() calls, no randomness.
public struct GLKResultsPackager: Sendable {

    public init() {}

    /// Word-boundary containment: returns true when at least 60% of the
    /// answer's distinctive words appear in the source.
    ///
    /// This is the same simple word-presence primitive the judge-audit checker
    /// uses — not a substring search, not NLP. A word is a lowercased
    /// alphanumeric token. The threshold tolerates paraphrasing and punctuation
    /// differences while still catching clear non-containment.
    ///
    /// Distinctive words exclude stopwords and short tokens (≤ 3 chars).
    func wordBoundaryContains(answer: String, inSource source: String) -> Bool {
        let answerWords = tokenise(answer).filter { $0.count > 3 && !stopwords.contains($0) }
        guard !answerWords.isEmpty else {
            // All answer words are short/stopwords: containment indeterminate → true.
            return true
        }
        let sourceWords = Set(tokenise(source))
        let hits = answerWords.filter { sourceWords.contains($0) }
        return Double(hits.count) / Double(answerWords.count) >= 0.60
    }

    /// Tokenise text into lowercase alphanumeric tokens.
    private func tokenise(_ text: String) -> [String] {
        text.components(separatedBy: .init(charactersIn: " \t\n.,;:!?\"'()[]{}"))
            .map { $0.lowercased() }
            .filter { !$0.isEmpty }
    }

    /// Minimal English stopword list for the containment signal.
    private let stopwords: Set<String> = [
        "the", "and", "for", "that", "this", "with", "from", "have", "not",
        "are", "was", "were", "been", "they", "their", "there", "what",
        "when", "where", "which", "will", "would", "could", "should", "about",
    ]
}
