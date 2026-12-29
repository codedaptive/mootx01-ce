//! The precise-recall recipe's entry point. Over 150 lines: it is one function whose three steps share local state.

use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use neuron_kit::{
    reduce_late, ReductionCandidate, ReductionQuery, DEFAULT_SURVIVOR_MULTIPLE,
};

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::span_hits_by_id;

use super::PreciseMatch;

/// Coarse-grab `pool` candidates for `query`, re-rank them by the named
/// reduction `composition`, and return the top `limit`.
///
/// - `composition`: the named reduction composition from `CompositionGrid`
///   (e.g. "hamming+tokenExact", "weighted-all"; "dense-fused" only with the
///   whole-record float lane). `None`, or an unknown name, selects the default
///   `text` composition.
///
/// Returns up to `limit` matches, descending by composition precision. A recall
/// failure propagates as `RecipeRunError::Substrate`.
// AriaMcpKit calls it positionally as `run_precise_recall` (rust/src/recipe_tools/execute_precise_recall_typed.rs); a parameter struct would change that cross-kit API.
#[allow(clippy::too_many_arguments)]
pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    pool: usize,
    composition: Option<&str>,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<Vec<PreciseMatch>, RecipeRunError> {
    // The pool must be at least `limit`: the bounded reduce returns the top
    // `limit` of the pool, so a smaller pool would shrink the result. The result
    // is never smaller than a plain coarse grab.
    let pool_size = pool.max(limit);

    // a. GLK FETCH: coarse, high-recall grab. .unionBest fuses BM25 + vector +
    //    dense; scoring is .raw (the high-recall lane). Nothing is pruned here;
    //    the precision re-rank below supplies the discrimination.
    //
    //    Hydration is .full, so each hit's drawer carries its body in this single
    //    scored recall. The body map backs the narrow-then-hydrate closure below,
    //    which reads survivor bodies from that map rather than issuing a second
    //    estate read, so the bodies are fetched here, once.
    //
    //    TRACE BUDGET: `pool_size` is the scan width; `trace_limit` is the
    //    caller's `limit`. Origin stays Internal, so no trace rows are written
    //    (B-10a).
    let frame = RecallFrame {
        filter_chain: vec![filter],
        hydration_level: HydrationLevel::Full,
        limit: Some(pool_size),
        // LocusKit ordering carries no relevance signal, so relevance comes from
        // the recall director's scoring mode. ByEventTimeDesc gives a stable initial
        // page order; UnionBest with query_text delivers relevance.
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: Some(limit),
    };
    let request = GLKRecallRequest {
        frame,
        mode: GLKRecallMode::UnionBest,
        scoring: GLKRecallScoring::Raw,
        limit: pool_size,
        fallback: RecallFallbackPolicy::AllowDegraded,
        query_text: Some(query.to_string()),
        trace_limit: Some(limit),
        origin: genius_locus_kit::recall::RecallOrigin::Internal,
        // No RecallShape steering: relevance comes from the reduction composition
        // below, not from GLK's signed-weight fusion.
        recall_shape: None,
        // The door this recipe serves: trace rows and the developer signal log
        // carry it. `composition` stays None on an internal-origin request.
        door: Some("recall_precise".to_string()),
        composition: None,
        frontier_k: None,
        // GENIUSLOCUSKIT_SPEC § 11.18 (anomalous-flag admission gate): internal recall — no anomalous-flag filter applied.
        anomalous_filter: None,
        chest_diversity: None,
        // Sub-span scoring is off. It is an additive-cost stage, and every caller
        // names the switch (ruling 2026-09-07).
        sub_span_scoring: genius_locus_kit::recall::GLKSubSpanScoring::Off,
        rerank_directive: None,
    };
    let result = coord
        .recall_scored(handle, request, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    // b. REDUCTION COMPOSITION — project each pooled hit (with its DENSE signal
    //    carried from GLK) into a ReductionCandidate. The candidate's coarse-pool
    //    index is its tie-break rank. The query's lattice anchor is the one the
    //    GLK recall derived and carried on the result (set on the reduction query
    //    below); the `lattice` signal is neutral only when that anchor is empty.
    //
    //    Read the estate's provisioned recall tuning, so named_with_tuning can apply
    //    a tuned mmr_lambda. GLK returns the default manifest for an estate with
    //    none provisioned, and named_with_tuning is a no-op for the default
    //    manifest. A read error propagates as a SubstrateError under
    //    "provisioned_recall_tuning".
    let recall_tuning = coord
        .provisioned_recall_tuning(handle)
        .map_err(|e| SubstrateError::new("provisioned_recall_tuning", format!("{e:?}")))?;
    let comp = neuron_kit::composition_grid::named_with_tuning(composition, &recall_tuning);
    // Query-side GENIUSLOCUS_ENGINEERING_COOKBOOK § 8.3 (lattice distance) anchor. It lets lattice-bearing compositions fire;
    // the default text composition never reads it.
    //
    // The anchor is derived once, in the GLK UnionBest fetch (recall_scored ->
    // recall_union_best -> recall_fetch::run), and carried on the result. Read it here. Do not
    // call query_anchor again on the same text. An unanchorable query leaves both
    // fields empty, so the lattice signal stays neutral.
    let mut reduction_query = ReductionQuery::new(query);
    reduction_query.udc_code = result.query_lattice_anchor
        .as_ref().map(|(udc, _)| udc.clone()).unwrap_or_default();
    reduction_query.qid = result.query_lattice_anchor
        .as_ref().map(|(_, qid)| qid.clone()).unwrap_or_default();

    // Build the body map (id → content) from the .full pool. Then form a
    // body-free candidate set, so reduce_late hydrates only the survivors.
    let mut body_map: HashMap<String, String> = HashMap::new();
    // Event time by id, read from the hydrated hits so the reduce (which
    // carries no dates) can hand it back on every match.
    let event_times: HashMap<String, Option<i64>> = result
        .hits
        .iter()
        .map(|hit| (hit.id.clone(), hit.drawer.as_ref().map(|d| d.event_time)))
        .collect();
    // Span hit by id, for the same reason: the reduce carries no span hits.
    let span_hits = span_hits_by_id(&result.hits);
    let candidates: Vec<ReductionCandidate> = result
        .hits
        .iter()
        .enumerate()
        .map(|(index, hit)| {
            let mut candidate = ReductionCandidate::from_hit(hit, index, node_names);
            if !candidate.content.is_empty() {
                body_map.insert(candidate.id.clone(), candidate.content.clone());
                // Strip the body: the SELECTION lane is body-free; the closure
                // refills it for the survivors only.
                candidate.content = String::new();
            }
            candidate
        })
        .collect();

    // c. NARROW-THEN-HYDRATE BOUNDED REDUCE: the dense signals narrow the wide
    //    body-free pool, and only the bounded survivors are hydrated from the body
    //    map. A content-only composition (the default `text`) has no dense term,
    //    so every candidate is hydrated and the ranking matches an eager reduce.
    let ranked = reduce_late(
        &comp,
        &reduction_query,
        &candidates,
        limit,
        DEFAULT_SURVIVOR_MULTIPLE,
        |ids| {
            let mut out = HashMap::new();
            for id in ids {
                if let Some(body) = body_map.get(id) {
                    out.insert(id.clone(), body.clone());
                }
            }
            out
        },
    );

    Ok(ranked
        .into_iter()
        .map(|candidate| PreciseMatch {
            event_time: event_times.get(&candidate.id).copied().flatten(),
            span_hit: span_hits.get(&candidate.id).cloned(),
            id: candidate.id,
            room: candidate.room,
            content: candidate.content,
            // precision_score is the weighted-sum composition score stamped
            // during the reduce fold (reduction_composition::reduce). It reflects
            // the re-rank signal, not the coarse fusion score (score.final_score),
            // so downstream discrimination classification sees the signal that
            // drove the ordering.
            score: candidate.precision_score,
        })
        .collect())
}
