// ShingleSimilarity.swift
//
// Character-shingle Jaccard similarity — the substrate-owned set
// similarity primitive used by recall-ranking diversity passes (MMR).
//
//   sim(a, b) = |S(a) ∩ S(b)| / |S(a) ∪ S(b)|
//
// where S(x) is the set of 3-Unicode-scalar lowercase shingles (contiguous
// scalar windows) of x. Identical non-empty strings score 1.0; strings with
// no shared shingle score 0.0.
//
// WHY THIS LIVES IN THE SUBSTRATE (I-25). NeuronKit's MMR rerank term
// (`HybridRecallEngine.shingleSimilarity`) and GeniusLocusKit's unionBest
// MMR deduplication term (`RecallDirector.recallUnionBest` step 10) shingle
// through this file, so the math has one owner here. GLK cannot depend on
// NeuronKit (layering — GLK is the composition layer, above NeuronKit's
// siblings). Both kits depend on SubstrateML, which sits below both. Both
// shingle each text once with `shingles(_:)` and compare the sets with
// the set overload of `similarity(_:_:)`.
//
// DETERMINISM AND CONFORMANCE. The math is a pure function of the two
// input strings — no locale-sensitive transforms, no stemming, no
// tokeniser, no randomness, no clock. Case folding is `lowercased()`
// The result is an f32 ratio of two integer cardinalities, so the value
// is bit-identical and conformance-gated.
//
// EDGE-CASE CONTRACT:
//   - A string shorter than the window (1–2 Unicode scalars) yields a single
//     shingle: the whole (lowercased) string. The empty string yields
//     the empty set.
//   - When BOTH shingle sets are empty (both inputs empty), similarity
//     is 0.0 by definition (no overlap).
//   - When the union is non-empty, similarity is |∩| / |∪| in f32.
//
// Used by:
//   NeuronKit HybridRecallEngine — MMR rerank similarity term
//   GeniusLocusKit RecallDirector — unionBest MMR deduplication term

import Foundation

/// Character-shingle Jaccard similarity over strings.
///
/// The substrate-owned set-similarity primitive for recall-ranking
/// diversity passes. Pure, deterministic, conformance-gated to
/// bit-identity across ports.
public enum ShingleSimilarity {

    /// Shingle window width. Three-scalar windows are the recall
    /// path's standard: long enough to discriminate near-duplicate
    /// content, short enough to share substrings across paraphrases.
    public static let windowSize: Int = 3

    /// The set of `windowSize`-scalar lowercase shingles of `s`.
    ///
    /// Folds to lowercase, then windows over every contiguous
    /// `windowSize`-scalar run (Unicode scalars). A string shorter than the window
    /// yields a single shingle — the whole lowercased string — unless
    /// it is empty, in which case the set is empty.
    ///
    /// - Parameter s: the input string.
    /// - Returns: the deduplicated shingle set.
    public static func shingles(_ s: String) -> Set<String> {
        let lower = s.lowercased()
        // Windows run over Unicode scalars, not extended grapheme clusters:
        // a combining sequence such as "a\u{0301}bc" is three Characters but
        // four scalars. The Rust port uses the same scalar windows, so the
        // shingle set stays byte-identical across ports.
        let chars = Array(lower.unicodeScalars)
        guard chars.count >= windowSize else {
            // 1–2 scalars collapse to a single whole-string shingle;
            // the empty string yields no shingle at all.
            return chars.isEmpty ? [] : [String(String.UnicodeScalarView(chars))]
        }
        var out = Set<String>()
        out.reserveCapacity(chars.count - (windowSize - 1))
        for i in 0...(chars.count - windowSize) {
            out.insert(String(String.UnicodeScalarView(chars[i..<(i + windowSize)])))
        }
        return out
    }

    /// Jaccard similarity over the character-shingle sets of `a` and `b`.
    ///
    /// Returns `|S(a) ∩ S(b)| / |S(a) ∪ S(b)|` as an f32. Two empty
    /// inputs (both shingle sets empty) score 0.0; otherwise the ratio
    /// of intersection to union cardinality.
    ///
    /// - Parameters:
    ///   - a: the first string.
    ///   - b: the second string.
    /// - Returns: similarity in `[0, 1]`.
    public static func similarity(_ a: String, _ b: String) -> Float32 {
        similarity(shingles(a), shingles(b))
    }

    /// Jaccard over PRE-COMPUTED shingle sets — the same math as the
    /// string overload, which delegates here (I-25: one implementation
    /// per substrate atomic). Exists so a caller comparing one corpus
    /// pairwise (e.g. NeuronKit's MMR rerank) can shingle each text ONCE
    /// and reuse the sets: rebuilding both sets per pairwise call is
    /// prohibitively slow at pool scale. `|A ∩ B| / |A ∪ B|`, with the union
    /// computed as |A| + |B| − |A ∩ B| (identical value, no set
    /// materialization).
    public static func similarity(_ sa: Set<String>, _ sb: Set<String>) -> Float32 {
        // Both empty: no shingles to compare, define as fully dissimilar.
        if sa.isEmpty && sb.isEmpty { return 0 }
        let inter = sa.intersection(sb).count
        let union = sa.count + sb.count - inter
        // Union can be zero only if both sets are empty, handled above;
        // the guard keeps the division provably safe for any future edit.
        guard union > 0 else { return 0 }
        return Float32(inter) / Float32(union)
    }
}
