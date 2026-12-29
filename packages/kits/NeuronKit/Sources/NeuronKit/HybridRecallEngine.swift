// HybridRecallEngine.swift
// Over 150 lines: `rerank` is one function of about 130 lines.
//
// The pure RRF + MMR rerank engine behind `hybridRecall` (HybridRecall.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// Internal reranking engine. Conformance tests drive it against shared
/// vectors. The engine is pure data-in, data-out; no substrate access,
/// no clocks, no randomness.
internal enum HybridRecallEngine {

    /// Apply RRF fusion (k = `tuning.rrfK`) and MMR rerank
    /// (λ = `tuning.mmrLambda`) to `drawers` and return the reranked list.
    /// Pure function; deterministic for identical inputs.
    ///
    /// When `cueTerms` is non-empty the two RRF lanes become genuinely
    /// independent: L-lexical ranks drawers by distinct-cue-term-match count
    /// descending (input-order tie-break); L-semantic is input order (recency).
    /// When `cueTerms` is empty, both lanes equal input order — output is
    /// bit-identical to the single-list order (hard requirement for
    /// callers that pass no query).
    static func rerank(drawers: [Drawer], tuning: RecallFrameTuning, cueTerms: [String] = []) -> [Drawer] {
        guard !drawers.isEmpty else { return [] }

        // Build the lexical rank order.
        // When cueTerms is non-empty: rank by DISTINCT cue-term-match count
        // descending, input-order tie-break. Distinct count — not occurrence
        // count — is intentional: generic terms that appear many times in one
        // drawer award only +1, so they cannot inflate a drawer above one that
        // matches more distinct cue terms. Ties break by input index (stable).
        // When cueTerms is empty: lexical order == input order, so both lanes
        // collapse to the same sequence and the RRF math produces the same
        // score vector.
        let lexicalOrder: [Int]
        if cueTerms.isEmpty {
            lexicalOrder = Array(drawers.indices)
        } else {
            let lowTerms = cueTerms.map { $0.lowercased() }
            // (matchCount, originalIndex) pairs for stable sort.
            let scored: [(Int, Int)] = drawers.indices.map { idx in
                let lower = drawers[idx].content.lowercased()
                let distinct = lowTerms.filter { lower.contains($0) }.count
                return (distinct, idx)
            }
            // Sort by count DESC; input index ASC as stable tie-break.
            let sorted = scored.sorted { a, b in
                a.0 != b.0 ? a.0 > b.0 : a.1 < b.1
            }
            lexicalOrder = sorted.map { $0.1 }
        }

        // Map originalIndex → lexical rank for O(1) lookup.
        var lexRank = [Int: Int]()
        lexRank.reserveCapacity(drawers.count)
        for (rank, idx) in lexicalOrder.enumerated() {
            lexRank[idx] = rank
        }

        // RRF with genuinely independent lanes:
        // L-lexical: ranked by distinct-cue-term count (or input order when
        // cueTerms is empty).  L-semantic: input order (recency — the verb's
        // natural ordering). When cueTerms is empty both lanes equal input
        // order and the formula reduces to the single-list math —
        // bit-identical output guaranteed.
        var rrfScore: [Int: Float] = [:]
        rrfScore.reserveCapacity(drawers.count)
        for semRank in drawers.indices {
            let lRank = lexRank[semRank] ?? semRank
            let lexical = 1.0 / Float(tuning.rrfK + lRank + 1)
            let semantic = 1.0 / Float(tuning.rrfK + semRank + 1)
            rrfScore[semRank] = tuning.bm25Weight * lexical + tuning.vectorWeight * semantic
        }

        // MMR rerank. Selects the next drawer that maximises
        // λ × Sim(d, Q) − (1−λ) × max_j Sim(d, dⱼ_selected).
        // Sim(d, Q) is the normalised RRF score (already encodes "how
        // relevant the verb considered this drawer to the query frame").
        // Sim(d, dⱼ) is the deterministic shingle-overlap similarity
        // between two drawers' verbatim content — delegates to
        // SubstrateML.ShingleSimilarity (the substrate-owned kernel, I-25).
        // Vector-free; stable and conformance-gated across versions.
        let lambda = tuning.mmrLambda
        let maxRRF = rrfScore.values.max() ?? 1.0
        let minRRF = rrfScore.values.min() ?? 0.0
        // Normalise RRF into [0, 1] so the relevance term scales
        // comparably with the [0, 1] similarity term. Falls back to
        // 0.5 when every score is equal (single-row or degenerate
        // input).
        let rrfRange = maxRRF - minRRF
        func relevance(_ idx: Int) -> Float {
            guard rrfRange > 0 else { return 0.5 }
            return ((rrfScore[idx] ?? minRRF) - minRRF) / rrfRange
        }

        var remaining = Set(drawers.indices)
        var selected: [Int] = []
        selected.reserveCapacity(drawers.count)

        // Shingle each drawer ONCE and memoize pairwise similarities. The
        // selection loop below evaluates candidate-vs-selected pairs across
        // every step (~n³/6 evaluations); computing each from raw strings
        // rebuilt both shingle sets per call, which is too slow for pools of a
        // few hundred drawers. With cached
        // sets and a pair memo the distinct work is at most n²/2 set
        // intersections. Output is bit-identical — same substrate kernel,
        // same values, computed once.
        let shingleSets = drawers.map { ShingleSimilarity.shingles($0.content) }
        var pairMemo: [Int: Float] = [:]
        func pairSimilarity(_ a: Int, _ b: Int) -> Float {
            let (lo, hi) = a < b ? (a, b) : (b, a)
            let key = lo &* drawers.count &+ hi
            if let cached = pairMemo[key] { return cached }
            // ADR-027 D3: one container, one topic; the shingle term otherwise.
            let value: Float = tuning.chestDiversity
                && drawers[lo].parentNodeId.lowercased() == drawers[hi].parentNodeId.lowercased()
                ? 1.0 : ShingleSimilarity.similarity(shingleSets[lo], shingleSets[hi])
            pairMemo[key] = value
            return value
        }

        while !remaining.isEmpty {
            var bestIdx = -1
            var bestScore: Float = -.infinity
            // Iterate in stable order (input order) so ties break
            // deterministically — bit-identical across versions.
            for idx in drawers.indices where remaining.contains(idx) {
                let rel = relevance(idx)
                let maxSim: Float
                if selected.isEmpty {
                    maxSim = 0
                } else {
                    var m: Float = 0
                    for s in selected {
                        let sim = pairSimilarity(idx, s)
                        if sim > m { m = sim }
                    }
                    maxSim = m
                }
                let score = lambda * rel - (1 - lambda) * maxSim
                if score > bestScore {
                    bestScore = score
                    bestIdx = idx
                }
            }
            remaining.remove(bestIdx)
            selected.append(bestIdx)
        }

        return selected.map { drawers[$0] }
    }
}
