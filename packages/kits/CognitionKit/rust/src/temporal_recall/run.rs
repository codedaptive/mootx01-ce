//! The temporal-recall recipe's entry point. Over 150 lines: it is one function whose stages share local state and closures.

use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use neuron_kit::query_date_window::{
    expand_month_only, padded_window, parse_query_date_expression, window_contains,
    QueryDateParse, QueryDateWindow,
};
use neuron_kit::{
    named_composition, reduce_late, ReductionCandidate, ReductionQuery,
    DEFAULT_SURVIVOR_MULTIPLE,
};

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::{pool_then_dated_span_hits, span_hits_by_id};

use super::explicit_bound::explicit_bound;
use super::{
    epoch_ms_to_iso, iso_to_epoch_ms, TemporalGrab, TemporalMatch, TemporalRecallOutcome, TemporalWindowMode,
    TEMPORAL_MAX_PAD_DAYS, TEMPORAL_RERANK_CAP,
};

/// Runs temporal recall. Tight mode without a resolvable window is caller misuse
/// and returns an error.
#[allow(clippy::too_many_arguments)]
pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    pool: usize,
    mode: TemporalWindowMode,
    grab: TemporalGrab,
    from: Option<&str>,
    to: Option<&str>,
    now: i64,
    node_names: &HashMap<String, (String, String)>,
) -> Result<TemporalRecallOutcome, RecipeRunError> {
    let pool_size = pool.max(limit);

    // b. GLK fetch, the same grab precise_recall makes. `.full` hydration takes one
    //    round-trip. The body map backs late hydration; selection is body-free.
    let fetch = |fetch_filter: Filter| -> Result<_, RecipeRunError> {
        let frame = RecallFrame {
            filter_chain: vec![fetch_filter],
            hydration_level: HydrationLevel::Full,
            limit: Some(pool_size),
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
            recall_shape: None,
            // The door names the trace rows and the signal log file. Composition
            // stays None on an internal-origin request.
            door: Some("recall_temporal".to_string()),
            composition: None,
            frontier_k: None,
            // GENIUSLOCUSKIT_SPEC § 11.18 (anomalous-flag admission gate): internal recall — no anomalous-flag filter applied.
            anomalous_filter: None,
            chest_diversity: None,
            // Sub-span scoring is an additive cost this recipe does not request.
            // Callers name the switch explicitly.
            sub_span_scoring: genius_locus_kit::recall::GLKSubSpanScoring::Off,
            rerank_directive: None,
        };
        coord
            .recall_scored(handle, request, now)
            .map_err(|e| SubstrateError::new("recall", format!("{e:?}")).into())
    };
    let result = fetch(filter.clone())?;

    let mut body_map: HashMap<String, String> = HashMap::new();
    let mut strip = |mut candidate: ReductionCandidate| -> ReductionCandidate {
        if !candidate.content.is_empty() {
            body_map.insert(candidate.id.clone(), candidate.content.clone());
            candidate.content = String::new();
        }
        candidate
    };
    let mut candidates: Vec<ReductionCandidate> = result
        .hits
        .iter()
        .enumerate()
        .map(|(index, hit)| strip(ReductionCandidate::from_hit(hit, index, node_names)))
        .collect();
    // Span hit by id: the candidates and the fold carry none. When the dated
    // grab below runs, it replaces these with `pool_then_dated_span_hits`,
    // pool hits first; the first hit per id with a span wins.
    let mut span_hits = span_hits_by_id(&result.hits);

    // Take the GENIUSLOCUS_ENGINEERING_COOKBOOK § 8.3 (lattice distance) anchor from the GLK result. The GLK UnionBest fetch
    // (recall_scored -> recall_union_best -> recall_fetch::run) derives it once, so callers
    // must not call query_anchor on the same text.
    let result_lattice_anchor = result.query_lattice_anchor.clone();

    // a. Window resolution. Explicit bounds win. A month-only query expands
    //    against the pool's own event-time years.
    let mut windows: Vec<QueryDateWindow> = Vec::new();
    let mut source = "none";
    if from.is_some() || to.is_some() {
        let start = match from {
            Some(f) => explicit_bound(f, true)
                .map_err(|e| SubstrateError::new("temporal_recall", e))?,
            None => "0000-01-01T00:00:00Z".to_string(),
        };
        let end = match to {
            Some(t) => explicit_bound(t, false)
                .map_err(|e| SubstrateError::new("temporal_recall", e))?,
            None => "9999-12-31T23:59:59Z".to_string(),
        };
        windows.push(QueryDateWindow { start, end, matched_text: "explicit".into() });
        source = "explicit";
    } else {
        match parse_query_date_expression(query) {
            QueryDateParse::Anchored(w) => {
                windows = w;
                source = "parsed";
            }
            QueryDateParse::MonthOnly { month, matched_text } => {
                let years: Vec<i32> = candidates
                    .iter()
                    .filter_map(|c| c.event_time)
                    .map(|ms| epoch_ms_to_iso(ms)[0..4].parse::<i32>().unwrap())
                    .collect();
                if let (Some(&lo), Some(&hi)) = (years.iter().min(), years.iter().max()) {
                    windows = expand_month_only(month, &matched_text, lo..=hi);
                    source = "parsed";
                }
            }
            QueryDateParse::None => {}
        }
    }
    // Date-seeking: the query asks for a date and states none, so no window can
    // apply. Loose mode ranks rows with a real event date (event_time != filed_at)
    // first. The caller reads the date from event_time.
    let date_seeking = windows.is_empty()
        && neuron_kit::query_date_window::is_date_seeking_query(query);
    if date_seeking {
        source = "date-seeking";
    }
    if windows.is_empty() && mode == TemporalWindowMode::Tight {
        return Err(SubstrateError::new(
            "temporal_recall",
            "temporal_recall: window \"tight\" requires a date — none was parsed from \
             the query and no from/to was supplied".to_string(),
        )
        .into());
    }

    // b'. Dated grab (ruling Q1): union a date-indexed fetch into the pool.
    //     Windows are pre-padded to the ±10 cap, so sliding expansion has material.
    if grab == TemporalGrab::Dated && !windows.is_empty() {
        let window_filters: Vec<Filter> = windows
            .iter()
            .filter_map(|w| {
                let padded = padded_window(w, TEMPORAL_MAX_PAD_DAYS);
                match (iso_to_epoch_ms(&padded.start), iso_to_epoch_ms(&padded.end)) {
                    (Some(s), Some(e)) => Some(Filter::All(vec![
                        Filter::EventAfter(s),
                        Filter::EventBefore(e),
                    ])),
                    _ => None,
                }
            })
            .collect();
        if !window_filters.is_empty() {
            let dated = fetch(Filter::All(vec![
                filter.clone(),
                Filter::Any(window_filters),
            ]))?;
            let seen: std::collections::HashSet<String> =
                candidates.iter().map(|c| c.id.clone()).collect();
            let base = candidates.len();
            span_hits = pool_then_dated_span_hits(&result.hits, &dated.hits);
            for (index, hit) in dated.hits.iter().enumerate() {
                if seen.contains(&hit.id) {
                    continue;
                }
                // Dated-only candidates rank after the lexical pool: the
                // affinity fold, not arrival order, decides their place.
                candidates.push(strip(ReductionCandidate::from_hit(
                    hit, base + index, node_names)));
            }
        }
    }

    // c. Window application with sliding expansion (ruling Q2). pad_days(c) is the
    //    smallest pad at which a candidate falls inside some window. The applied pad
    //    is the smallest whose member count reaches `limit`, or the cap if none does.
    let pad_days_of = |c: &ReductionCandidate| -> Option<i64> {
        let ms = c.event_time?;
        if windows.is_empty() {
            return None;
        }
        let iso = epoch_ms_to_iso(ms);
        (0..=TEMPORAL_MAX_PAD_DAYS).find(|&pad| {
            windows.iter().any(|w| window_contains(&padded_window(w, pad), &iso))
        })
    };
    // Date-seeking membership: a candidate is a member when it carries a
    // REAL event date (event_time present and != filed_at); pad 0. The
    // ordinary path computes sliding-window pads.
    let flagged: Vec<(ReductionCandidate, Option<i64>)> = candidates
        .iter()
        .map(|c| {
            let pad = if date_seeking {
                match (c.event_time, c.filed_at) {
                    (Some(e), Some(f)) if e != f => Some(0),
                    _ => None,
                }
            } else {
                pad_days_of(c)
            };
            (c.clone(), pad)
        })
        .collect();
    let mut applied_pad: i64 = 0;
    if !windows.is_empty() {
        while applied_pad < TEMPORAL_MAX_PAD_DAYS
            && flagged.iter().filter(|(_, p)| p.is_some_and(|p| p <= applied_pad)).count()
                < limit
        {
            applied_pad += 1;
        }
    }
    let members: Vec<(ReductionCandidate, i64)> = flagged
        .iter()
        .filter_map(|(c, p)| p.filter(|p| *p <= applied_pad).map(|p| (c.clone(), p)))
        .collect();
    let outsiders: Vec<(ReductionCandidate, Option<i64>)> = flagged
        .into_iter()
        .filter(|(_, p)| p.map_or(true, |p| p > applied_pad))
        .collect();

    // c''. Within-window re-rank (ruling Q3). Pad-first over the affinity fold,
    //      bounded by TEMPORAL_RERANK_CAP. Overflow keeps coarse order.
    let mut preselected = members;
    preselected.sort_by_key(|(c, p)| (*p, c.coarse_rank));
    let overflow: Vec<(ReductionCandidate, i64)> =
        preselected.split_off(preselected.len().min(TEMPORAL_RERANK_CAP));
    let fold_set = preselected;
    let pad_by_id: HashMap<String, i64> =
        fold_set.iter().map(|(c, p)| (c.id.clone(), *p)).collect();
    let comp = named_composition(None);
    // Query-side GENIUSLOCUS_ENGINEERING_COOKBOOK § 8.3 (lattice distance) anchor. Lattice-bearing compositions read it. The
    // default text composition does not. Use the anchor taken from the GLK result
    // above, and do not derive it again. An unanchorable query leaves both fields
    // "", which keeps the lattice signal neutral.
    let mut reduction_query = ReductionQuery::new(query);
    reduction_query.udc_code = result_lattice_anchor
        .as_ref().map(|(udc, _)| udc.clone()).unwrap_or_default();
    reduction_query.qid = result_lattice_anchor
        .as_ref().map(|(_, qid)| qid.clone()).unwrap_or_default();
    let fold_candidates: Vec<ReductionCandidate> =
        fold_set.iter().map(|(c, _)| c.clone()).collect();
    let fold_limit = fold_candidates.len();
    let folded = reduce_late(
        &comp,
        &reduction_query,
        &fold_candidates,
        fold_limit,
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
    // Pad-first over the affinity order. The sort is stable on (pad, affinity index).
    let mut folded_with_keys: Vec<(i64, usize, ReductionCandidate)> = folded
        .into_iter()
        .enumerate()
        .map(|(index, c)| {
            let pad = pad_by_id.get(&c.id).copied().unwrap_or(0);
            (pad, index, c)
        })
        .collect();
    folded_with_keys.sort_by_key(|(pad, index, _)| (*pad, *index));
    let mut ranked_members: Vec<(ReductionCandidate, i64)> = folded_with_keys
        .into_iter()
        .map(|(pad, _, c)| (c, pad))
        .collect();
    ranked_members.extend(overflow);

    // Final ordering. Loose keeps everything: members first, then outsiders in
    // coarse order. Tight returns members only.
    let survivors: Vec<(ReductionCandidate, Option<i64>)> = match mode {
        TemporalWindowMode::Loose => ranked_members
            .into_iter()
            .map(|(c, p)| (c, Some(p)))
            .chain(outsiders)
            .take(limit)
            .collect(),
        TemporalWindowMode::Tight => ranked_members
            .into_iter()
            .map(|(c, p)| (c, Some(p)))
            .take(limit)
            .collect(),
    };

    // d. Survivor bodies. The fold hydrates its own survivors. Outsiders and
    //    overflow read the pre-fetched map here.
    let matches = survivors
        .into_iter()
        .map(|(c, pad)| TemporalMatch {
            id: c.id.clone(),
            room: c.room.clone(),
            content: if c.content.is_empty() {
                body_map.get(&c.id).cloned().unwrap_or_default()
            } else {
                c.content.clone()
            },
            event_time: c.event_time.map(epoch_ms_to_iso),
            in_window: pad.is_some(),
            pad_days: pad,
            span_hit: span_hits.get(&c.id).cloned(),
        })
        .collect();

    let applied_pad = if windows.is_empty() { 0 } else { applied_pad };
    Ok(TemporalRecallOutcome {
        matches,
        windows,
        window_source: source.to_string(),
        mode,
        grab,
        applied_pad,
    })
}
