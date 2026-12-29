// NeuronKit+ReduceLate.swift
//
// The late-hydration reduce over a `NeuronKit.ReductionComposition` (ReductionComposition.swift).

import Foundation

extension NeuronKit {
    /// NARROW-THEN-HYDRATE reduce — the dense-first body-saving path.
    ///
    /// Runs the composition's BODY-FREE (dense) signals over the entire wide
    /// pool first, narrows to a bounded survivor set on that dense score, and
    /// ONLY THEN hydrates the survivors' bodies (via `hydrate`) to evaluate the
    /// content signals (`text`/`tokenExact`) and the content-shingle `mmr`
    /// re-rank. The wide pool's bodies are never read — bodies are read for the
    /// survivors alone.
    ///
    /// Equivalence with `reduce`:
    ///   - PURE-DENSE composition (no content term): identical ranking; the wide
    ///     SELECTION pool is scored body-free (the latency win), then the FINAL
    ///     top-k alone are hydrated for OUTPUT — the returned records always
    ///     carry their bodies. Hydration is bounded to ≈ `limit` records, not the
    ///     pool, so the body-free selection win holds.
    ///   - CONTENT-ONLY composition (no dense term, e.g. the default `text`):
    ///     there is no dense signal to narrow on, so EVERY candidate is a
    ///     survivor and the result is bit-identical to `reduce` — no body saving,
    ///     no regression. The default recipe is unchanged.
    ///   - MIXED composition: the dense signals pre-rank the pool; the top
    ///     `max(limit · survivorMultiple, limit)` survivors (clamped to the pool)
    ///     are hydrated and the FULL composition re-scores them. `survivorMultiple`
    ///     is generous by default so a content-promotable candidate is not pruned
    ///     before hydration — the over-prune lesson; the gauntlet confirms
    ///     found@k holds. The bounded reduce never returns fewer than the coarse
    ///     grab would.
    ///
    /// - Parameters:
    ///   - composition: the named weighted composition to apply.
    ///   - query: the query context (text + optional lattice anchor).
    ///   - candidates: the wide coarse pool, in coarse order (index = coarse rank).
    ///     Candidates carry the dense signal already (Step 2); their `content`
    ///     is expected to be EMPTY (body-free) and is filled by `hydrate`.
    ///   - limit: how many ranked candidates to return.
    ///   - survivorMultiple: survivor-set size as a multiple of `limit` for a
    ///     mixed composition. Defaults to 8 — a few× the limit, bounded.
    ///   - hydrate: an async closure that, given a survivor id set, returns each
    ///     id's body text. This is the GLK-owned late-hydration capability
    ///     passed down from the recipe; NeuronKit never reaches the store itself.
    /// - Returns: up to `limit` candidates, descending by composition precision,
    ///   each survivor carrying its hydrated body.
    public static func reduceLate(
        composition: ReductionComposition,
        query: ReductionQuery,
        candidates: [ReductionCandidate],
        limit: Int,
        survivorMultiple: Int = 8,
        hydrate: ([String]) async throws -> [String: String]
    ) async throws -> [ReductionCandidate] {
        guard !candidates.isEmpty, limit > 0 else { return [] }

        // PURE-DENSE shortcut (SELECTION lane, body-free). When the composition
        // needs no content at all, `reduce` SELECTS the final top-k touching no
        // body — but the SELECTION lane carries empty content. The two-lane
        // principle: the unhydrated lane SELECTS; the OUTPUT must always be
        // MATERIALIZED. So we hydrate the SELECTED top-k (≈ `limit` records, not
        // the wide pool) before returning, preserving the body-free latency win
        // on the wide SELECTION while still returning non-empty content.
        if !composition.needsContent {
            let selected = reduce(composition: composition, query: query,
                                  candidates: candidates, limit: limit)
            return try await hydrateCandidates(selected, using: hydrate)
        }
        if composition.densePerCandidateTerms.isEmpty {
            // No dense signal to narrow on: hydrate the whole pool, then reduce.
            // The returned top-k are already materialized by this full-pool
            // hydration — no separate final-output pass needed.
            let hydrated = try await hydrateCandidates(candidates, using: hydrate)
            return reduce(composition: composition, query: query,
                          candidates: hydrated, limit: limit)
        }

        // MIXED: rank the pool body-free on the dense terms, keep the top
        // survivors, hydrate only those, then run the FULL composition on them.
        let denseTerms = composition.densePerCandidateTerms
        let denseScored: [(candidate: ReductionCandidate, dense: Double)] =
            candidates.map { candidate in
                var sum = 0.0
                for term in denseTerms where term.weight != 0 {
                    sum += term.weight * reductionScore(term.signal, query: query, candidate: candidate)
                }
                return (candidate, sum)
            }
        // Stable dense sort: dense score desc, then coarse rank asc (the pool's
        // bodies are empty here, so the content tie-break of `reduce` is not
        // available pre-hydration — coarse rank is the deterministic fallback).
        let denseRanked = denseScored.sorted { lhs, rhs in
            if lhs.dense != rhs.dense { return lhs.dense > rhs.dense }
            return lhs.candidate.coarseRank < rhs.candidate.coarseRank
        }.map(\.candidate)

        // Bounded survivor set: a few× the limit, never below `limit`, never
        // above the pool. The true target cannot be pruned out of a generous
        // survivor window before content has a chance to promote it.
        // Safe multiplication: limit * survivorMultiple can overflow when both
        // values are large; report the overflow and clamp to pool size instead
        // of returning a silently-wrong negative count.
        let (product, overflowed) = limit.multipliedReportingOverflow(by: max(survivorMultiple, 1))
        let survivorCount = min(candidates.count, max(limit, overflowed ? candidates.count : product))
        let survivors = Array(denseRanked.prefix(survivorCount))

        // Hydrate ONLY the survivors, then run the FULL composition (dense +
        // content + optional mmr) over them via the shared `reduce`.
        let hydrated = try await hydrateCandidates(survivors, using: hydrate)
        return reduce(composition: composition, query: query,
                      candidates: hydrated, limit: limit)
    }

    /// Hydrate a candidate set: fetch each id's body via `hydrate` and return
    /// copies carrying that content. Candidates with no body returned keep their
    /// existing (empty) content. Order is preserved. Note: the reconstructed
    /// copy does NOT carry `eventTime` or `isCurrentlyBelieved` — those are
    /// populated by the reduce fold, not the hydrate step. A `hydrate` failure
    /// propagates — the caller decides whether an unhydratable survivor set is a
    /// failed result (it is, for fail-closed recall) rather than this helper
    /// silently returning body-free candidates.
    static func hydrateCandidates(
        _ candidates: [ReductionCandidate],
        using hydrate: ([String]) async throws -> [String: String]
    ) async throws -> [ReductionCandidate] {
        let bodies = try await hydrate(candidates.map(\.id))
        return candidates.map { c in
            guard let body = bodies[c.id], body != c.content else { return c }
            // Preserve precisionScore: it is set by the reduce fold AFTER
            // hydration (for mixed compositions) or carried through unchanged
            // (for pure-dense compositions). The hydrate step only fills bodies;
            // it must not reset the precision score.
            // Preserve eventTime and isCurrentlyBelieved: these are structural
            // columns read at body-free hydration time (pool load) and must
            // survive the content-fill hydration step. Losing them silently
            // drops temporal state from the candidate before the precision fold
            // and the temporal scorer reads them.
            return ReductionCandidate(
                id: c.id, content: body, room: c.room, score: c.score,
                udcCode: c.udcCode, qid: c.qid,
                udcFacets: c.udcFacets, coarseRank: c.coarseRank,
                eventTime: c.eventTime, filedAt: c.filedAt, isCurrentlyBelieved: c.isCurrentlyBelieved,
                precisionScore: c.precisionScore)
        }
    }
}
