// Over 150 lines: one sequential recipe body (gate, tuning, two recall lanes, rerank, synthesis) that a move-only split cannot divide.
use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use neuron_kit::{rerank, synthesize, DrawerRow, DrawerRowMeta, RecallFrameTuning, RecallPage};

use crate::capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
use crate::error::{RecipeError, RecipeRunError, SubstrateError};

use super::public_capture_provenance::public_capture_provenance;
use super::{emit_recipe_complete, emit_recipe_start, GroundedOutput, GROUNDING_POOL_BOUND};

// The body shared by the three public entry points takes their parameters unchanged plus the provenance-gate and scoring choices, so its argument list follows their cross-kit signatures.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_grounded_synthesis_impl(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    tuning: RecallFrameTuning,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
    cue_terms: &[String],
    cap: Option<usize>,
    query: Option<&str>,
    scored_lane_scoring: GLKRecallScoring,
    exclude_provenance_sensitive: bool,
) -> Result<GroundedOutput, RecipeRunError> {
    // B-5: verify capabilities before any substrate touch. A capability gate
    // failure propagates as RecipeRunError::Recipe.
    verify_capabilities(
        &[
            NeuronKitCapability::HybridRecall,
            NeuronKitCapability::Synthesize,
        ],
        &shipped_capabilities(),
    )?;

    // Reject cap = 0 before any work. `usize` rules out negatives, so zero is the
    // only value that would silently yield an empty synthesis set (`.take(0)` on
    // the reranked pool). Like the TooManyPlans and TooManyOriginEntries guards,
    // this fails before any work begins.
    if let Some(0) = cap {
        return Err(RecipeRunError::Recipe(RecipeError::InvalidCap { value: 0 }));
    }

    // Precedence: caller explicit tuning, then the estate-provisioned manifest,
    // then the spec constant. A caller passing the default tuning gets the
    // provisioned manifest in its place. GLK returns the default manifest for an
    // estate with none provisioned, and a default manifest keeps the caller's
    // tuning, so the unprovisioned case costs one estate meta read and an
    // equality check. A read error (a refused read, a quiesced handle)
    // propagates as RecipeRunError::Substrate under "provisioned_recall_tuning".
    let tuning = if tuning == RecallFrameTuning::default() {
        let manifest = coord
            .provisioned_recall_tuning(handle)
            .map_err(|e| SubstrateError::new("provisioned_recall_tuning", format!("{e:?}")))?;
        if manifest != genius_locus_kit::RecallTuningManifest::default() {
            RecallFrameTuning {
                bm25_weight: manifest.rrf_bm25_weight,
                vector_weight: manifest.rrf_vector_weight,
                // rrf_k is u32 in RecallTuningManifest and i32 in
                // RecallFrameTuning; cast is safe at spec-range values (≤ 512).
                rrf_k: manifest.rrf_k as i32,
                mmr_lambda: manifest.mmr_lambda,
                chest_diversity: false,
                // Preserve the caller's page_size: it is a display-paging
                // knob orthogonal to the RRF/MMR weights.
                page_size: tuning.page_size,
            }
        } else {
            tuning
        }
    } else {
        // An explicit caller tuning is used as given. The manifest does not apply.
        tuning
    };

    // Emit the start metric after the capability gate, so a call that fails the
    // gate emits no "start". `now` is caller-supplied, and no clock is read inside
    // the engine. `now` arrives in epoch milliseconds (the recall clock's unit);
    // the recipe-run `ts` is epoch seconds (SPEC § 11.1), so it is divided by 1000.
    let start_ts = now as f64 / 1000.0;
    emit_recipe_start("grounded_synthesis", start_ts);

    // Recall through the GLK recall verb. A recall failure, such as a stale
    // handle, propagates as RecipeRunError::Substrate.
    //
    // Hydration is forced to Full. Synthesis reads patterns and themes from
    // drawer bodies, and per LOCUSKIT_SPEC § 5 B-12 a Structured recall returns
    // content as "" (blob loading is skipped). Synthesizing over those rows would
    // silently yield an empty-pattern context, the same failure class as the
    // Contradiction recipe.
    let mut full_frame = frame;
    full_frame.hydration_level = HydrationLevel::Full;

    // Grounded pool: the recipe builds both lanes itself.
    //   Lane A (lexical): base frame plus an OR of ContentMatches predicates over
    //   the cue terms, wide-bounded. Reaches rows that literally contain a
    //   distinctive question word.
    //   Lane B (scored): base frame without the cue predicate, driven by the raw
    //   query through the GLK scored search (UnionBest/Raw, BM25 + vector, the
    //   lane PreciseRecall's coarse grab uses). Reaches relevant rows that share
    //   no question words.
    // Union: scored hits first in relevance order, then lane-A extras in frame
    // (recency) order, deduplicated by id. The reranker's semantic lane takes its
    // input order, so this ordering is what makes that lane mean relevance.
    let grounded = !cue_terms.is_empty();
    let mut lane_a_frame = full_frame.clone();
    let mut scored_rows: Option<Vec<locus_kit::drawer::Drawer>> = None;
    if grounded {
        let pool_bound = cap.unwrap_or(0).max(GROUNDING_POOL_BOUND);
        lane_a_frame.filter_chain.push(Filter::Any(
            cue_terms.iter().map(|t| Filter::ContentMatches(t.clone())).collect(),
        ));
        lane_a_frame.limit = Some(pool_bound);
        if let Some(q) = query {
            let mut lane_b_frame = full_frame.clone();
            lane_b_frame.limit = Some(pool_bound);
            let request = GLKRecallRequest {
                frame: lane_b_frame,
                mode: GLKRecallMode::UnionBest,
                scoring: scored_lane_scoring,
                limit: pool_bound,
                fallback: RecallFallbackPolicy::AllowDegraded,
                query_text: Some(q.to_string()),
                trace_limit: Some(cap.unwrap_or(tuning.page_size as usize)),
                origin: genius_locus_kit::recall::RecallOrigin::Internal,
                recall_shape: None,
                // The door this recipe serves. Trace rows and the signal log file name
                // carry it. Composition stays None on an internal-origin request.
                door: Some("synthesize".to_string()),
                composition: None,
                frontier_k: None,
                // GENIUSLOCUSKIT_SPEC § 11.18 (anomalous-flag admission gate): internal recall applies no anomalous-flag filter.
                anomalous_filter: None,
                chest_diversity: None,
                // Sub-span scoring is an additive-cost stage this recipe does not
                // request; every caller names the switch (ruling 2026-09-07).
                sub_span_scoring: genius_locus_kit::recall::GLKSubSpanScoring::Off,
                rerank_directive: None,
            };
            let result = coord
                .recall_scored(handle, request, now)
                .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
            // Scoring-evidence gate. A lane-B hit that arrived only via the bitmap
            // lane has no relevance rank. Under AllowDegraded the scored request
            // falls back to a bitmap scan ordered by recency. Treating that order as
            // relevance would bring back recency dominance. Only hits with scoring
            // evidence (BM25, Hamming, or dense cosine) form the relevance lead
            // block. Bitmap-only hits are dropped, and lexically relevant ones arrive
            // via lane A. A hit whose drawer failed hydration is also skipped, since
            // it has no body for the synthesizer or the term lane.
            use genius_locus_kit::recall::RecallEvidencePath as Ev;
            scored_rows = Some(
                result
                    .hits
                    .into_iter()
                    .filter(|h| {
                        h.sources.iter().any(|s| {
                            matches!(s, Ev::CorpusBm25 | Ev::VectorHamming | Ev::VectorDense)
                        })
                    })
                    .filter_map(|h| h.drawer)
                    .collect(),
            );
        }
    }
    let lane_a = coord
        .recall(handle, lane_a_frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let scored_lead_count = scored_rows.as_ref().map_or(0, |s| s.len());
    let mut drawers: Vec<locus_kit::drawer::Drawer> = match scored_rows {
        Some(scored) => {
            let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
            let mut union = Vec::with_capacity(scored.len() + lane_a.len());
            for d in scored {
                if seen.insert(d.id.clone()) {
                    union.push(d);
                }
            }
            for d in lane_a {
                if seen.insert(d.id.clone()) {
                    union.push(d);
                }
            }
            union
        }
        None => lane_a,
    };
    if exclude_provenance_sensitive {
        drawers.retain(|drawer| public_capture_provenance(drawer.provenance));
    }

    // Project to DrawerRow for rerank and to per-id metadata for synthesis.
    // Recalled rows are active, so they count as currently believed. The caller's
    // recall frame decides which rows surface. DrawerRow carries only id and
    // content, and synthesis uses first-line excerpts.
    let rows: Vec<DrawerRow> = drawers
        .iter()
        .map(|d| DrawerRow {
            id: d.id.clone(),
            content: d.content.clone(),
        })
        .collect();
    let meta_by_id: HashMap<String, DrawerRowMeta> = drawers
        .iter()
        .map(|d| {
            let (wing, room) = node_names
                .get(&d.parent_node_id)
                .cloned()
                .unwrap_or_default();
            (
                d.id.clone(),
                DrawerRowMeta {
                    parent_node_id: d.parent_node_id.clone(),
                    wing,
                    room,
                    is_currently_believed: true,
                    // Carry provenance so make_key_insights can decode it
                    // fail closed and admit only Normal and Elevated.
                    provenance: d.provenance,
                },
            )
        })
        .collect();

    // Rerank with the cue-term lexical lane. When cue_terms is non-empty, the
    // lexical rank sorts by distinct-cue-term-match count, descending. When empty,
    // the input order is kept. Metadata is realigned to the reranked order so
    // synthesize's index-matched lookups stay correct.
    //
    // Recency must not dominate. When cue terms exist but the semantic lane has no
    // genuine relevance (no scored lane, or it degraded to zero evidence-bearing
    // hits), the fusion split must be lexical-dominant, with recency only a
    // tie-break. The default 0.3/0.7 split is valid two-lane weighting only when
    // the lead block is real. The recency lane's RRF spread grows with pool size
    // while the adjacent-rank lexical gap stays constant, so an unguarded split
    // lets recency win. This recipe enforces the RECENCY-SHALL-NOT-DOMINATE
    // invariant itself, since it composes both lanes. rrf_k, mmr_lambda, and
    // page_size always come from the caller.
    let effective_tuning = if grounded && scored_lead_count == 0 {
        RecallFrameTuning {
            bm25_weight: 1.0,
            vector_weight: 0.0,
            ..tuning.clone()
        }
    } else {
        tuning.clone()
    };
    let reranked = rerank(&rows, &effective_tuning, cue_terms);

    // Grounding is a ranking guarantee: a row carrying an explicit cue term is
    // presented before every row carrying none. The scored lane may add broad
    // semantic candidates, and the fused order depends on the evidence that lane
    // yields. The stable partition keeps the hybrid order inside each bucket and
    // makes the cue-first contract hold regardless of that evidence. Pinned by
    // selected_synthesis_ranks_cue_matches_before_unrelated_rows (AriaMcpKit
    // dispatch tests).
    let reranked = if cue_terms.is_empty() {
        reranked
    } else {
        let normalized_cues = cue_terms
            .iter()
            .map(|term| term.to_lowercase())
            .collect::<Vec<_>>();
        let (cue_matches, other_rows): (Vec<_>, Vec<_>) = reranked.into_iter().partition(|row| {
            let content = row.content.to_lowercase();
            normalized_cues.iter().any(|term| content.contains(term))
        });
        cue_matches.into_iter().chain(other_rows).collect()
    };

    // Apply the cap before synthesis, so the synthesizer's work is bounded by the
    // caller's limit. Applying it after rerank keeps the most cue-relevant drawers,
    // not the most recent.
    let reranked = match cap {
        Some(n) => reranked.into_iter().take(n).collect::<Vec<_>>(),
        None => reranked,
    };

    let meta: Vec<DrawerRowMeta> = reranked
        .iter()
        .map(|r| meta_by_id.get(&r.id).cloned().unwrap_or_default())
        .collect();

    // Synthesize the capped, reranked set as one terminal page. Read-only (NeuronKit
    // C-9), with no estate write.
    let page = RecallPage {
        rows: reranked,
        page_index: 0,
        is_last: true,
    };
    let drawer_count = page.rows.len();
    // Cue-grounded: every ranked survivor must be visible in the document, so
    // key_insights scales to the synthesized set. Digest mode (no cue terms)
    // keeps the 3-row bound.
    let max_key_insights = if cue_terms.is_empty() { 3 } else { drawer_count };
    let context = synthesize(&page, &meta, max_key_insights);

    // Emit the complete metric. drawer_count is final before the emit, so the
    // return value is identical whether monitoring is on or off (C-Det).
    emit_recipe_complete("grounded_synthesis", drawer_count, start_ts);

    Ok(GroundedOutput {
        context,
        drawer_count,
        ranked_ids: page.rows.iter().map(|r| r.id.clone()).collect(),
    })
}
