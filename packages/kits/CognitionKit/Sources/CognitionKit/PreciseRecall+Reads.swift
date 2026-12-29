import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension PreciseRecall {
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        pool: Int = defaultPool,
        composition: String? = nil,
        now: Date
    ) async throws -> [PreciseMatch] {
        let poolSize = max(pool, limit)

        let frame = LocusKit.RecallFrame(
            filterChain: [filter],
            hydrationLevel: .bitmapOnly,
            limit: poolSize,
            ordering: .byEventTimeDesc)
        let request = GLKRecallRequest(
            frame: frame,
            mode: .unionBest,
            scoring: .raw,
            limit: poolSize,
            fallback: .allowDegraded,
            queryText: query,
            traceLimit: limit,
            origin: .internal,
            door: "recall_precise",
            subSpanScoring: .off)
        let result = try await reads.recall(handle, request, now: now)

        // b. REDUCTION COMPOSITION: each body-free pooled hit becomes a
        //    NeuronKit.ReductionCandidate with its dense signal from GLK. The
        //    coarse-pool index is the tie-break rank, so equal-precision
        //    near-duplicates keep the coarse order and the reduce is
        //    bit-reproducible. Content is empty here. The late hydration closure
        //    fills it for the survivors only.
        //
        //    Read the estate's recall tuning so named(_:applyingTuning:) can apply
        //    a tuned mmr_lambda. The verb returns .default for an estate with no
        //    tuning manifest; a thrown error (estate not open, storage refusal)
        //    propagates unchanged. named(_:applyingTuning:) is a no-op when
        //    tuning is .default, so an absent or default manifest changes nothing.
        let provisionedTuning = try await reads.provisionedRecallTuning(for: handle)
        let comp = NeuronKit.CompositionGrid.named(composition, applyingTuning: provisionedTuning)
        // Query-side lattice anchor (GENIUSLOCUS_ENGINEERING_COOKBOOK § 8.3 (lattice distance)). Lattice-bearing compositions read it.
        // The default text composition does not.
        //
        // Read the anchor from GLKRecallResult. Do not re-derive it. The
        // RecallDirector's compileSketch derives it once (single-derivation
        // doctrine). Callers MUST NOT call QueryLatticeAnchor.derive() again on the
        // same query text. A nil queryLatticeAnchor (an unanchorable query) gives
        // empty udcCode and qid, which keep the lattice signal neutral.
        let reductionQuery = NeuronKit.ReductionQuery(
            text: query,
            udcCode: result.queryLatticeAnchor?.udcCode ?? "",
            qid: result.queryLatticeAnchor?.qid ?? "")
        // Room display names for the pooled hits' parent nodes, so each
        // candidate's room is the display name, not the raw node id. A
        // resolver failure propagates.
        let nodeNames = try await RoomNameResolution.resolve(
            kit: reads, handle: handle, parentNodeIds: result.hits.map { $0.drawer?.parentNodeId })
        let candidates = result.hits.enumerated().map { index, hit in
            NeuronKit.ReductionCandidate.from(hit: hit, coarseRank: index, nodeNames: nodeNames)
        }
        // Event time and span hit by id, read from the hits so the reduce
        // (which carries neither) can hand them back on every match.
        let eventTimes = Dictionary(result.hits.map { ($0.id, $0.drawer?.eventTime) }, uniquingKeysWith: { a, _ in a })
        let spanHits = RoomNameResolution.spanHitsByID(result.hits)

        // c. NARROW-THEN-HYDRATE BOUNDED REDUCE: the dense signals narrow the
        //    body-free pool first. Only the survivors are hydrated, through the
        //    GLK-owned `hydrate` verb, and the content signals run on them. The
        //    reduce re-orders and truncates to `limit` and never prunes below the
        //    coarse grab. For a content-only composition such as `text`, no dense
        //    term narrows the pool, so every candidate is hydrated.
        // The hydration closure must not turn a hydrate failure into an empty
        // body map. Empty bodies would be indistinguishable from genuinely empty
        // content. A failed hydration is a failed recall, so the error propagates
        // out of `run` and the caller sees the fault.
        let ranked = try await NeuronKit.reduceLate(
            composition: comp, query: reductionQuery,
            candidates: candidates, limit: limit,
            hydrate: { ids in try await reads.hydrate(handle, ids: ids) })

        return ranked.map { candidate in
            // precisionScore is the composition score the reduce fold stamps onto
            // each candidate. It is the re-rank signal, not the coarse fusion
            // score, so downstream classification sees the signal that drove the
            // ordering.
            PreciseMatch(
                id: candidate.id, room: candidate.room,
                content: candidate.content, score: candidate.precisionScore,
                eventTime: eventTimes[candidate.id] ?? nil,
                spanHit: spanHits[candidate.id])
        }
    }
}
