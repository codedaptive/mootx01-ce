// NeuronKit+Reduce.swift
//
// The precise reduce over a `NeuronKit.ReductionComposition` (ReductionComposition.swift).

import Foundation

extension NeuronKit {
    /// Reduce `candidates` under `composition` against `query`, returning the
    /// top `limit` in precision order.
    ///
    /// Steps:
    ///   1. WEIGHTED SUM — each candidate's precision is the weighted sum of its
    ///      per-candidate signal scores. With no per-candidate term (a pure
    ///      `mmr` composition) every candidate ties at 0 and the coarse order is
    ///      preserved into the MMR pass.
    ///   2. STABLE SORT — descending by precision, tie-broken by ascending
    ///      coarse-pool rank, so the reduce is deterministic.
    ///   3. MMR RE-RANK (optional) — if the composition names `mmr`, apply a
    ///      content-shingle diversity re-rank over the sorted pool (vector-free,
    ///      the same proxy `HybridRecallEngine` uses under invariant B-1).
    ///   4. BOUNDED TRUNCATE — return the top `limit`. The pool is never pruned
    ///      below `limit`; the reduce only re-orders and truncates.
    ///
    /// - Parameters:
    ///   - composition: the named weighted composition to apply.
    ///   - query: the query context (text + optional lattice anchor).
    ///   - candidates: the coarse-grab pool, in coarse order (index = coarse rank).
    ///   - limit: how many ranked candidates to return.
    /// - Returns: up to `limit` candidates, descending by composition precision.
    public static func reduce(
        composition: ReductionComposition,
        query: ReductionQuery,
        candidates: [ReductionCandidate],
        limit: Int
    ) -> [ReductionCandidate] {
        guard !candidates.isEmpty, limit > 0 else { return [] }

        // 1. WEIGHTED SUM per candidate over the per-candidate terms.
        let perTerms = composition.perCandidateTerms
        let scored: [(candidate: ReductionCandidate, precision: Double)] =
            candidates.map { candidate in
                var sum = 0.0
                for term in perTerms where term.weight != 0 {
                    sum += term.weight * reductionScore(term.signal, query: query, candidate: candidate)
                }
                return (candidate, sum)
            }
        // Stamp each candidate with its composition precision score so callers
        // (e.g. PreciseRecall) can surface the re-rank score rather than the
        // coarse fusion score (`score.final`). Discrimination classification and
        // PreciseMatch.score should reflect the composition's correctness, not
        // the coarse lane's spread.
        let stamped: [ReductionCandidate] = scored.map { item in
            ReductionCandidate(
                id: item.candidate.id, content: item.candidate.content,
                room: item.candidate.room, score: item.candidate.score,
                udcCode: item.candidate.udcCode, qid: item.candidate.qid,
                udcFacets: item.candidate.udcFacets,
                coarseRank: item.candidate.coarseRank, eventTime: item.candidate.eventTime,
                filedAt: item.candidate.filedAt,
                isCurrentlyBelieved: item.candidate.isCurrentlyBelieved,
                precisionScore: item.precision)
        }

        // 2. STABLE SORT: precision desc, then a CONTENT-stable tie-break.
        //    Equal-precision near-duplicates are ordered by their content
        //    lexicographically, then by coarse rank as a final fallback. The
        //    content tie-break (not the coarse rank alone) is what makes the
        //    reduce DETERMINISTIC ACROSS RUNS: the coarse-grab pool order is
        //    itself unstable run-to-run because the backend mints a random UUID
        //    per drawer and the GLK RRF fusion tie-breaks equal lane scores on
        //    that UUID, so two runs over identical content produce different
        //    coarse orders. Tie-breaking the reduce on the stable content string
        //    removes that dependence: identical content → identical reduce order,
        //    regardless of which run minted which id. Coarse rank remains the
        //    last resort for the (degenerate) identical-content case.
        // Sort on the stamped candidates (each carries its precisionScore).
        var ranked = stamped.sorted { lhs, rhs in
            if lhs.precisionScore != rhs.precisionScore { return lhs.precisionScore > rhs.precisionScore }
            if lhs.content != rhs.content { return lhs.content < rhs.content }
            return lhs.coarseRank < rhs.coarseRank
        }

        // 3. MMR RE-RANK (optional, set-level): re-order the sorted pool to
        //    penalize content redundancy, λ-weighted against the position-derived
        //    relevance. Vector-free shingle proxy (B-1), deterministic.
        if composition.hasMMR {
            ranked = mmrDiversityRerank(ranked, lambda: composition.mmrLambda)
        }

        // 3b. ASSEMBLY EXPANSION (optional, set-level): for each ranked
        //     candidate carrying a reference code, pull its split-fact partner
        //     (the pool record sharing that code) up to immediately follow it,
        //     so both halves of a split fact are co-surfaced inside the bounded
        //     window. Runs over the WHOLE ranked pool before the truncate, so a
        //     partner sitting past `limit` is promoted into the returned set.
        if composition.hasAssembly {
            ranked = assemblyExpand(ranked)
        }

        // 4. BOUNDED TRUNCATE — never below the coarse pool; just the top `limit`.
        return Array(ranked.prefix(limit))
    }
}
