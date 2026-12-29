import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension ShapedRecall {
    /// Session-hybrid recall path: hybridRecall scored lane, then the temporal
    /// window and speaker-aware boosts. Kept out of `run()` for readability.
    func runSessionHybrid(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads,
        kit: GeniusLocusKit,
        appliedPreset: String
    ) async throws -> Output {
        // Build the RecallFrame for hybridRecall's primary lane. The full
        // filter chain passes through so the session window constraints
        // (createdAfter/createdBefore if present) are enforced as hard
        // filters at the substrate level; SessionHybridFusion then extracts
        // the same bounds to also apply a SOFT boost for in-window hits.
        let frame = LocusKit.RecallFrame(
            filterChain: [input.filter],
            hydrationLevel: .full,
            limit: input.limit,
            ordering: .byEventTimeDesc)

        // ScoredLane: a second GLK recall in unionBest/raw mode driven by the
        // query text. Evidence-bearing hits from this lane form the relevance
        // lead block in hybridRecall's union, separating genuine relevance
        // from pure recency (the RECENCY-SHALL-NOT-DOMINATE invariant).
        let scoredLane = ScoredLane(
            frame: frame,
            queryText: input.query,
            traceLimit: input.limit,
            door: "recall_shaped")

        // Derive cue terms by splitting the query on spaces. The cue terms drive
        // the RECENCY-SHALL-NOT-DOMINATE fallback: when the scored lane produces
        // zero evidence-bearing hits, hybridRecall switches to lexical-dominant
        // fusion (bm25Weight 1.0, vectorWeight 0.0), so keyword-relevant recency
        // wins rather than mixing with a degraded similarity signal. The count is
        // capped at SessionHybridFusion.cueTermsCap (see cueTerms(from:)).
        let cueTerms = SessionHybridFusion.cueTerms(from: input.query)

        // `.default` tuning is hybridRecall's own default for this call.
        let stream = try await hybridRecallHook(
            frame, estate, kit, input.now, .default, cueTerms, scoredLane)

        // Drain every page into a flat drawer array before boosting, so the boost
        // sees the complete candidate set, and record each row's span hit from
        // its page (the first per id wins). `for await` is used because
        // RecallStream.AsyncIterator.next() does not throw.
        var allDrawers: [Drawer] = []
        var spanHits: [String: SpanRerankHit] = [:]
        for await page in stream {
            allDrawers.append(contentsOf: page.rows)
            for row in page.rows where spanHits[row.id] == nil {
                spanHits[row.id] = page.spanHit(for: row)
            }
        }

        // Apply temporal and speaker boosts as a secondary sort key. The reach of
        // the boosts is described in SessionHybridFusion.
        let boosted = SessionHybridFusion.boost(
            drawers: allDrawers,
            filter: input.filter,
            query: input.query,
            limit: input.limit)

        // Project to PreciseMatch. The room is the parent node's display name,
        // "" when unknown; content is the verbatim filed text.
        let nodeNames = try await RoomNameResolution.resolve(
            kit: reads, handle: estate, parentNodeIds: boosted.map { $0.drawer.parentNodeId })
        let matches = boosted.map { pair -> PreciseMatch in
            PreciseMatch(
                id: pair.drawer.id,
                room: RoomNameResolution.room(pair.drawer.parentNodeId, in: nodeNames),
                content: pair.drawer.content,
                score: pair.score,
                eventTime: pair.drawer.eventTime,
                spanHit: spanHits[pair.drawer.id])
        }

        return Output(matches: matches, appliedPreset: appliedPreset)
    }
}
