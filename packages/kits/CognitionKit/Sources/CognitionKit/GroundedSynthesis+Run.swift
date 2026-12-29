import Foundation
import GeniusLocusKit
import IntellectusLib
import NeuronKit

extension GroundedSynthesis {

    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        // Spec B-5: verify capabilities before any substrate touch.
        try verifyCapabilities(required: requiredCapabilities)

        // Reject a zero cap before any work begins. A zero cap would synthesize an
        // empty set, which is a vacuous result, so it is a caller error. Array.prefix
        // traps on a negative length, and this guard rejects negative caps too.
        if let cap = input.cap {
            guard cap > 0 else {
                throw RecipeError.invalidCap(value: cap)
            }
        }

        // Start time for the paired telemetry events: the caller's `now` in
        // epoch seconds. No clock is read, and the returned value does not
        // depend on it.
        let startTs = input.now.timeIntervalSince1970
        // Emit the "start" event. When monitoring is off, the autoclosure in
        // emitRecipeStart is never evaluated. The cost is one atomic load and a branch.
        emitRecipeStart(name: name, ts: startTs)

        // 1. Hybrid recall over the single GLK recall-verb boundary
        //    (NeuronKit B-1). Returns a paged, MMR-reranked stream.
        //
        //    Hydration is forced to .full. ContextSynthesizer reads drawer
        //    bodies, and per LOCUSKIT_SPEC § 5 B-12 a .structured recall returns empty
        //    content. Synthesizing over those rows would silently yield an
        //    empty context.
        var fullFrame = input.frame
        fullFrame.hydrationLevel = .full
        // Forward cueTerms so the lexical RRF lane ranks by distinct-term-match
        // count. Empty cueTerms leaves the input-order recency lane.
        //
        // Grounded pool. The recipe owns both lanes:
        //   Lane A (lexical): the base frame plus an OR of contentMatches
        //   predicates over the cue terms, wide-bounded. Reaches rows that
        //   contain a distinctive question word.
        //   Lane B (scored): the base frame without the cue predicate, driven by
        //   the raw query through the GLK scored search (`.unionBest`/`.raw`,
        //   BM25 + vector). Reaches relevant rows that share no question words.
        let grounded = !input.cueTerms.isEmpty
        var laneAFrame = fullFrame
        var scoredLane: ScoredLane? = nil
        if grounded {
            let poolBound = max(input.cap ?? 0, Self.groundingPoolBound)
            laneAFrame.filterChain.append(
                .any(input.cueTerms.map { .contentMatches($0) }))
            laneAFrame.limit = poolBound
            if let query = input.query {
                var laneBFrame = fullFrame
                laneBFrame.limit = poolBound
                scoredLane = ScoredLane(
                    frame: laneBFrame,
                    queryText: query,
                    traceLimit: input.cap ?? input.tuning.pageSize,
                    scoring: input.scoredLaneScoring,
                    door: "synthesize")
            }
        }

        // Lane weighting is owned by hybridRecall, so recency does not dominate.
        // With cue terms and no relevant scored hits, the result is lexical-dominant.
        // With a live scored lead block, the caller's fusion split is honored.
        // The recipe passes its tuning through unchanged.
        let stream = try await hybridRecallHook(
            laneAFrame, estate, kit, input.now, input.tuning, input.cueTerms, scoredLane)

        // 2. Drain every page. hybridRecall reranks the FULL result before
        //    paging, so concatenating page rows in order keeps the rerank order
        //    for synthesis. Accumulate pages, not rows, so the ambiguous `Drawer`
        //    name never has to be spelled here. Each row's span hit is recorded
        //    from its page (the first per id wins), so it travels with the row
        //    into the synthesized page.
        var pages: [RecallStream.Page] = []
        var spanHits: [String: SpanRerankHit] = [:]
        for await page in stream {
            pages.append(page)
            for row in page.rows where spanHits[row.id] == nil {
                spanHits[row.id] = page.spanHit(for: row)
            }
        }
        let recalledRows = pages.flatMap { $0.rows }
        let admittedRows = input.excludeProvenanceSensitive
            ? recalledRows.filter { Self.publicCaptureProvenance($0.provenance) }
            : recalledRows

        // Cue-first partition. The scored lane can admit broad semantic candidates,
        // so the hybrid order alone does not guarantee that a row with a cue term
        // comes first. The stable partition keeps the hybrid order inside each
        // bucket and enforces cue-first by construction.
        let normalizedCues = input.cueTerms.map { $0.lowercased() }
        let carriesCue = { (content: String) -> Bool in
            let lowered = content.lowercased()
            return normalizedCues.contains { lowered.contains($0) }
        }
        let allRows = normalizedCues.isEmpty
            ? admittedRows
            : admittedRows.filter { carriesCue($0.content) }
                + admittedRows.filter { !carriesCue($0.content) }

        // Cap after reranking and before synthesis. Synthesis work is then bounded
        // by the caller's limit, not the pool size. nil = no truncation.
        let rowsToSynthesize = input.cap.map { Array(allRows.prefix($0)) } ?? allRows

        // 3. Synthesize over the capped, reranked set, presented as one terminal
        //    page carrying the span hits of those rows only. Read-only
        //    (NeuronKit C-9): no estate write.
        let synthesizedIDs = Set(rowsToSynthesize.map(\.id))
        let combined = RecallStream.Page(
            rows: rowsToSynthesize, pageIndex: 0, isLast: true,
            spanHits: spanHits.filter { synthesizedIDs.contains($0.key) }
        )
        // Cue-grounded: every ranked survivor must be visible in the document,
        // so keyInsights scales to the synthesized set. Digest mode keeps the
        // 3-row default.
        let context = try await ContextSynthesizer.synthesize(
            from: combined,
            estate: estate,
            maxKeyInsights: input.cueTerms.isEmpty ? 3 : rowsToSynthesize.count
        )

        // Emit the "complete" event. stepCount is the post-cap drawer count, so
        // telemetry reflects the synthesizer's actual work. Telemetry does not
        // change the output (C-Det).
        emitRecipeComplete(name: name, stepCount: rowsToSynthesize.count, ts: startTs)

        return Output(
            context: context,
            drawerCount: rowsToSynthesize.count,
            rankedIDs: rowsToSynthesize.map(\.id))
    }
}
