// HybridRecallFromSource.swift
// Over 150 lines: `hybridRecall(_:source:now:tuning:cueTerms:scoredLane:)` is one function of about 195 lines.
//
// Hybrid recall over a `HybridRecallSource`; the public `hybridRecall` (HybridRecall.swift) delegates here.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// Hybrid recall over the estate reads in `source`. The public
/// `hybridRecall(_:handle:on:now:tuning:cueTerms:scoredLane:)` delegates here
/// with `HybridRecallSource.estate(glk:handle:now:)`; parameters and errors are
/// as documented there.
func hybridRecall(
    _ frame: RecallFrame,
    source: HybridRecallSource,
    now: Date,
    tuning: RecallFrameTuning = .default,
    cueTerms: [String] = [],
    scoredLane: ScoredLane? = nil
) async throws -> RecallStream {
    // Elapsed latency only; this clock value is never stored or compared as a result.
    let start = Date().timeIntervalSince1970

    // Resolve per-estate recall tuning with caller-explicit > provisioned > spec
    // precedence. When the caller uses `.default` and the estate carries a
    // provisioned "recall_tuning" manifest key, the manifest's four knobs
    // (rrf_k, mmr_lambda, rrf_bm25_weight, rrf_vector_weight) override the
    // spec constants. A caller who constructs a non-default RecallFrameTuning
    // keeps their values unchanged — their explicit values win. pageSize has
    // no manifest equivalent and always comes from the caller's tuning.
    // GLK's `provisionedRecallTuning(for:)` itself returns `.default` when the
    // key is absent or its stored value is malformed, so an estate with no key
    // recalls byte-identically to the spec constants. A failure of the read
    // itself (`GeniusLocusKitError.estateNotOpen` for a handle that is not
    // open) propagates to the caller, as in the Rust port.
    //
    // Over a live estate this propagation cannot be told apart from the recall
    // error below: both GLK reads (`provisionedRecallTuning(for:)`,
    // `provisionedPreference(_:for:)` in VerbSurface.swift) throw only
    // `estateNotOpen`, and `glk.recall` raises that same error for the same
    // handle (a quiesced handle passes both reads and fails at recall with
    // `estateQuiesced`). A fake `HybridRecallSource` separates them: a source
    // whose tuning or preference read throws fails at that read, before either
    // recall. No Swift test drives that propagation; the Rust twin's test is
    // rust/tests/hybrid_recall_preference_read.rs.
    let manifestTuning: RecallTuningManifest
    if tuning == .default {
        manifestTuning = try await source.provisionedRecallTuning()
    } else {
        // Caller supplied explicit values — skip the manifest read entirely.
        manifestTuning = .default
    }
    // When the caller used .default AND the manifest differs from the spec,
    // build a new RecallFrameTuning from the manifest's four knobs.
    // pageSize is not a manifest concern and is always taken from the caller.
    var resolvedTuning: RecallFrameTuning
    if tuning == .default && manifestTuning != .default {
        resolvedTuning = RecallFrameTuning(
            bm25Weight: manifestTuning.rrfBm25Weight,
            vectorWeight: manifestTuning.rrfVectorWeight,
            rrfK: manifestTuning.rrfK,
            mmrLambda: manifestTuning.mmrLambda,
            pageSize: tuning.pageSize)
    } else {
        resolvedTuning = tuning
    }
    // Chest-aware diversity (ADR-027 D3): the caller's flag, else the estate
    // preference `chest_recall_diversity`; off is byte-for-byte the shingle term.
    // The preference is read only when the caller's flag is off. GLK's verb
    // returns the preference default for an absent or malformed stored value;
    // a failure of the read itself (`estateNotOpen`) propagates to the caller.
    if !resolvedTuning.chestDiversity,
       try await source.provisionedPreference(.chestRecallDiversity) == .on {
        resolvedTuning = RecallFrameTuning(
            bm25Weight: resolvedTuning.bm25Weight, vectorWeight: resolvedTuning.vectorWeight,
            rrfK: resolvedTuning.rrfK, mmrLambda: resolvedTuning.mmrLambda,
            pageSize: resolvedTuning.pageSize, chestDiversity: true)
    }

    let frameRows = try await source.recallFrame(frame)

    // Union the two lanes. Scored hits lead in THEIR relevance order —
    // the reranker's semantic lane is input order, so the union's order
    // is what makes the semantic lane mean relevance. Frame-lane rows the
    // scored lane did not surface follow in their frame order (recency),
    // deduplicated by id. With no scored lane the union is exactly the
    // frame result and every downstream byte matches the single-lane path.
    //
    // SCORING-EVIDENCE GATE: a lane-B hit that arrived ONLY via the bitmap
    // lane carries no relevance rank — under `.allowDegraded` (in-memory
    // estates, absent providers) the scored request degrades to a bitmap
    // scan whose order is recency, and treating that order as relevance
    // would resurrect the recency-dominance failure the cue lane exists to
    // fix. Only hits bearing scoring evidence (BM25 / Hamming / dense
    // cosine) form the relevance lead block; bitmap-only lane-B hits are
    // dropped — anything lexically relevant among them arrives through the
    // frame lane anyway.
    //
    // The same loop fills the span map: a hit that enters the lead block
    // records its GLK span hit, if any, under its drawer id.
    let scoringEvidence: Set<RecallEvidencePath> =
        [.corpusBM25, .vectorHamming, .vectorDense]
    var scoredLeadCount = 0
    var spanHits: [RowID: SpanRerankHit] = [:]
    let drawers: [Drawer]
    if let scoredLane {
        let request = GLKRecallRequest(
            frame: scoredLane.frame,
            mode: .unionBest,
            scoring: scoredLane.scoring,
            limit: scoredLane.frame.limit ?? resolvedTuning.pageSize,
            fallback: .allowDegraded,
            queryText: scoredLane.queryText,
            traceLimit: scoredLane.traceLimit,
            origin: .internal,
            door: scoredLane.door,
            // Sub-span scoring is an additive-cost stage this caller does not
            // request; callers pass the switch explicitly.
            subSpanScoring: .off)
        let scored = try await source.recallScored(request)
        var seen = Set<String>()
        var union: [Drawer] = []
        union.reserveCapacity(scored.hits.count + frameRows.count)
        for hit in scored.hits {
            // A hit whose drawer failed hydration carries no body for the
            // synthesizer or the term lane — skip it rather than rank an
            // empty row.
            guard let drawer = hit.drawer,
                  !hit.sources.isDisjoint(with: scoringEvidence) else { continue }
            guard seen.insert(drawer.id).inserted else { continue }
            union.append(drawer)
            if let span = hit.spanHit { spanHits[drawer.id] = span }
        }
        scoredLeadCount = union.count
        for row in frameRows where seen.insert(row.id).inserted {
            union.append(row)
        }
        drawers = union
    } else {
        drawers = frameRows
    }

    // RECENCY-SHALL-NOT-DOMINATE invariant, owned here where both lanes are
    // known: when cue terms exist but the semantic lane carries no genuine
    // relevance (no scored lane requested, or it degraded to zero
    // evidence-bearing hits), the fusion split must be lexical-dominant —
    // recency strictly a tie-break. The default 0.3/0.7 split is honest
    // two-relevance-lane weighting ONLY when the lead block is real: the
    // recency lane's RRF spread grows with pool size while the
    // adjacent-rank lexical gap stays constant, so any blended weight
    // degrades to recency-first exactly on large estates. rrfK, mmrLambda,
    // and pageSize always come from the
    // resolved tuning (manifest-filled when the caller used .default, caller
    // values when an explicit RecallFrameTuning was passed).
    let effectiveTuning: RecallFrameTuning
    if !cueTerms.isEmpty && scoredLeadCount == 0 {
        effectiveTuning = RecallFrameTuning(
            bm25Weight: 1.0,
            vectorWeight: 0.0,
            rrfK: resolvedTuning.rrfK,
            mmrLambda: resolvedTuning.mmrLambda,
            pageSize: resolvedTuning.pageSize)
    } else {
        effectiveTuning = resolvedTuning
    }

    let reranked = HybridRecallEngine.rerank(drawers: drawers, tuning: effectiveTuning, cueTerms: cueTerms)
    let stream = RecallStream(rows: reranked, pageSize: resolvedTuning.pageSize, spanHits: spanHits)

    // Emit hybrid-recall telemetry at the operation boundary. Latency uses
    // elapsed wall time only and does not affect recall ranking. Metric
    // timestamps below use the caller's `now`, independently of the latency
    // measurement. Monitoring autoclosures skip
    // report construction when off, but the latency reads remain unconditional.
    //
    // `neuronkit.recall.latency_ms`: wall time from verb call to rerank done.
    // `neuronkit.recall.candidate_count`: drawers returned by the estate verb.
    // `neuronkit.recall.result_count`: drawers after MMR rerank (same count).
    // Both candidate and result counts are emitted so the Activity view can
    // display funnel depth (GUI §4.4 Activity).
    // Elapsed latency only; the absolute clock value never becomes a stored timestamp.
    let elapsed = (Date().timeIntervalSince1970 - start) * 1000.0
    // Use the estate UUID string as the tag value — stable across re-opens
    // of the same database, distinct per estate, never empty.
    let estateTag = source.estateUUID.uuidString

    Intellectus.report(.metric(
        name: "neuronkit.recall.latency_ms",
        value: elapsed,
        tags: ["estate": estateTag],
        ts: now.timeIntervalSince1970
    ))
    Intellectus.report(.metric(
        name: "neuronkit.recall.candidate_count",
        value: Double(drawers.count),
        tags: ["estate": estateTag],
        ts: now.timeIntervalSince1970
    ))
    Intellectus.report(.metric(
        name: "neuronkit.recall.result_count",
        value: Double(reranked.count),
        tags: ["estate": estateTag],
        ts: now.timeIntervalSince1970
    ))

    return stream
}
