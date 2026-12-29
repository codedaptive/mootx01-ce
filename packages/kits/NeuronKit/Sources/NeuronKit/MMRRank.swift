// MMRRank.swift
//
// Standalone Maximal Marginal Relevance (MMR) diversity rerank, per
// NEURONKIT_SPEC § 2 (standalone MMR) and NEURONKIT_INTERFACE
// "Hybrid recall + standalone MMR". MMR re-orders a recall result set to
// balance relevance against redundancy: each selection step picks the
// candidate that maximises
//
//     λ × relevance(candidate, query) − (1−λ) × maxSim(candidate, selected)
//
// where `selected` is the set already chosen. This is the canonical
// Engram-distance implementation the spec prescribes. It is distinct
// from the inline shingle-Jaccard MMR inside `HybridRecallEngine`,
// which is a vector-free proxy bounded by invariant B-1 (the wrapper
// has no Engram access). This file leaves the inline path unchanged.
//
// Relevance and similarity are derived from EngramLib's Hamming
// `distance(_:_:)` (range 0...256) normalised into [0, 1]:
//
//     score = 1 − distance / 256.0
//
// so identical engrams score 1.0 and bit-inverses score 0.0. The
// engine is pure data-in / data-out — no Drawer, no estate, no clocks,
// no randomness, so conformance tests run the same math against shared
// vectors (see `HybridRecallEngine`).

import EngramLib

/// MMR diversity rerank per NEURONKIT_SPEC § 2 (standalone MMR) and
/// NEURONKIT_INTERFACE "Hybrid recall + standalone MMR".
///
/// Re-orders `candidates` to balance relevance to `query` against
/// redundancy among the chosen rows, returning the top `k` in MMR
/// selection order.
///
/// `fingerprint` converts each candidate Drawer to its `Engram`. The
/// caller owns the estate and supplies the derivation (typically
/// `EstateFingerprintFamilies.fingerprint(of:)`), keeping this
/// function free of estate context per invariant B-1 — `mmrRank`
/// performs no substrate access of its own.
///
/// - Parameters:
///   - candidates: the rows to rerank, in their incoming order. The
///     incoming order is the tie-break basis (see below).
///   - query: the engram the relevance term is measured against.
///   - lambda: the MMR trade-off in [0, 1]. `1.0` is pure relevance
///     (closest-to-query first); `0.0` is pure diversity (each pick
///     maximises distance from what is already selected). Values
///     outside [0, 1] are a precondition violation — an out-of-range
///     lambda produces out-of-spec scores (the formula is only a
///     convex blend when lambda ∈ [0, 1]).
///   - k: the maximum number of rows to return. `k <= 0` returns
///     empty; `k >= candidates.count` returns all candidates reranked.
///   - fingerprint: per-candidate engram derivation owned by the caller.
/// - Returns: up to `k` candidates in MMR selection order. Ties are
///   broken by ascending input index, so the result is deterministic
///   and reproducible.
public func mmrRank(
    candidates: [Drawer],
    query: Engram,
    lambda: Float,
    k: Int,
    fingerprint: (Drawer) -> Engram
) -> [Drawer] {
    precondition(lambda >= 0 && lambda <= 1,
                 "lambda must be in [0, 1] (got \(lambda)): the MMR score is a "
                 + "convex blend only when lambda ∈ [0, 1]")
    guard k > 0, !candidates.isEmpty else { return [] }

    // Project candidates to engrams once, preserving index alignment,
    // so the engine works on plain fingerprints with no Drawer access.
    let fingerprints = candidates.map(fingerprint)
    let order = MMREngine.select(
        fingerprints: fingerprints,
        query: query,
        lambda: lambda,
        k: k
    )
    return order.map { candidates[$0] }
}
