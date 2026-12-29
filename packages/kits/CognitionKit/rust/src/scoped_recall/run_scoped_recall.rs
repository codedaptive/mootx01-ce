//! The scoped-recall recipe's entry point. Over 150 lines: it is one function whose stages share local state.

use std::collections::HashSet;

use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::fact_vectors::FactProbe;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallLane, RecallOrigin,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::{hit_span, resolve_room_names};

use super::{ScopedMatch, SCOPED_TUNNEL_CAP};

/// Runs scoped recall. See the module comment for the two stages.
///
/// `wing` is an optional wing every stage is confined to; empty means the
/// whole estate. `scope_hits` is how many cue hits seed the scope;
/// `seed_facts` how many facts each fact read (vector, BM25) seeds;
/// `fact_matches` how many memories each seed fact adds by span vector. Each
/// is clamped to at least 1. Returns matches in the question search's rank
/// order, each tagged with how it entered the scope; empty when the cue
/// finds no hit, no fact source and no fact-matched memory. An estate with
/// no Corpus is not an error: the cue has no hits and the fact stages and
/// the tunnels from their sources seed the scope.
#[allow(clippy::too_many_arguments)]
pub fn run_scoped_recall(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    cue: &str,
    query: &str,
    wing: &str,
    filter: Filter,
    limit: usize,
    scope_hits: usize,
    seed_facts: usize,
    fact_matches: usize,
    now: i64,
) -> Result<Vec<ScopedMatch>, RecipeRunError> {
    let safe_limit = limit.max(1);
    let safe_scope_hits = scope_hits.max(1);
    let safe_seed_facts = seed_facts.max(1);
    let safe_fact_matches = fact_matches.max(1);
    let base = if wing.is_empty() {
        filter
    } else {
        Filter::All(vec![filter, Filter::InWing(wing.to_string())])
    };

    // 1a. CUE HITS — the corpus lanes only (BM25 and vector), raw order,
    //     body-free: the scope needs ids, not bodies. Not unionBest, and
    //     FailClosed: the locus lane admits every drawer the frame allows
    //     (the newest first), so unionBest, or a CorpusOnly recall GLK
    //     degrades to the locus lane, would seed the scope with the estate's
    //     newest rows rather than the cue's matches. An estate with no
    //     Corpus reads as no cue hits; the fact and tunnel stages still seed
    //     the scope. A drawer enters the scope by matching the cue's text or
    //     by being tunnelled to one that does.
    let mut cue_frame = RecallFrame::new(vec![base.clone()]);
    cue_frame.hydration_level = HydrationLevel::BitmapOnly;
    cue_frame.limit = Some(safe_scope_hits);
    cue_frame.ordering = Ordering::ByEventTimeDesc;
    let cue_request = GLKRecallRequest::new(
        cue_frame,
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Raw,
        safe_scope_hits,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_query_text(cue)
    // The door this recipe serves: trace rows and the developer signal log carry it.
    .with_door("recall_scoped");
    let cue_hits = match coord.recall_scored(handle, cue_request, now) {
        Ok(result) => result.hits,
        Err(VerbDispatchError::RecallLaneUnavailable { lane: RecallLane::Corpus }) => Vec::new(),
        Err(e) => return Err(SubstrateError::new("recall", format!("{e:?}")).into()),
    };
    let mut hit_ids: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for hit in &cue_hits {
        if seen.insert(hit.id.to_lowercase()) {
            hit_ids.push(hit.id.clone());
        }
    }

    // 1a'. SEED FACTS — the facts the cue reaches: the nearest by fact
    //      vector (the cue encoded as a query against each fact's subject
    //      and body halves), then the BM25 matches over each fact's search
    //      projection, each read in its own order, deduplicated by fact id
    //      (first occurrence wins). With no active span encoder the vector
    //      read is empty and the BM25 read seeds alone. The source memory of
    //      each seed fact joins the scope: facts are the estate's distilled
    //      knowledge about a subject, and the cards they came from belong to
    //      the cue's neighbourhood whether or not the cue's own words appear
    //      in them. A source outside the caller's wing or filter is dropped
    //      by the search stage's frame, not here.
    let nearest = coord
        .facts_nearest(handle, &FactProbe::Text(cue.to_string()), safe_seed_facts)
        .map_err(|e| SubstrateError::new("facts_nearest", format!("{e:?}")))?;
    let lexical = coord
        .facts_matching_text(handle, cue, safe_seed_facts)
        .map_err(|e| SubstrateError::new("facts_matching_text", format!("{e:?}")))?;
    let mut seed_fact_ids: Vec<String> = Vec::new();
    let mut seed_sources: Vec<String> = Vec::new();
    let mut seen_facts: HashSet<String> = HashSet::new();
    let seeds = nearest
        .into_iter()
        .map(|m| (m.fact_id, m.source_drawer_id))
        .chain(lexical.into_iter().map(|m| (m.fact_id, m.source_drawer_id)));
    for (fact_id, source_drawer_id) in seeds {
        if seen_facts.insert(fact_id.clone()) {
            seed_fact_ids.push(fact_id);
            seed_sources.push(source_drawer_id);
        }
    }
    let mut fact_ids: Vec<String> = Vec::new();
    for source in seed_sources {
        if !source.is_empty() && seen.insert(source.to_lowercase()) {
            fact_ids.push(source);
        }
    }

    // 1a''. FACT MATCH — for each seed fact in the same order, the memories
    //       that state it: `memories_for_facts_at` passes `now` to its drawer
    //       recall, which stamps it only on trace rows (it does not decide
    //       which drawers the read sees), and scores every seed fact's two
    //       halves against every span-indexed drawer's span rows in ONE pass
    //       over the drawers, so the scan is paid once per recall, not once
    //       per seed fact. This reaches cards that say what the fact says
    //       without being its source and without sharing the cue's words.
    //       No score floor; the question search decides what ranks.
    let seed_refs: Vec<&str> = seed_fact_ids.iter().map(String::as_str).collect();
    let mut stated = coord
        .memories_for_facts_at(handle, &seed_refs, safe_fact_matches, now)
        .map_err(|e| SubstrateError::new("memories_for_facts_at", format!("{e:?}")))?;
    let mut fact_match_ids: Vec<String> = Vec::new();
    for fact_id in &seed_fact_ids {
        for m in stated.remove(fact_id).unwrap_or_default() {
            if seen.insert(m.drawer_id.to_lowercase()) {
                fact_match_ids.push(m.drawer_id);
            }
        }
    }
    if hit_ids.is_empty() && fact_ids.is_empty() && fact_match_ids.is_empty() {
        return Ok(Vec::new());
    }

    // 1b. TUNNEL FAR-ENDS — every drawer an active tunnel links to a hit or
    //     a fact source, either direction, drawer endpoints only (room-level
    //     edges name no drawer). Fact-matched memories are not walked: they
    //     joined by resemblance, not by the cue, and their tunnels would
    //     widen the scope a second step away. One batched read of every
    //     kind, both directions, for all the anchors, walked in its
    //     `filed_at` then id order; bounded only by the `SCOPED_TUNNEL_CAP`
    //     denial-of-service guard.
    let hit_set: HashSet<String> = hit_ids.iter().map(|id| id.to_lowercase()).collect();
    let fact_set: HashSet<String> = fact_ids.iter().map(|id| id.to_lowercase()).collect();
    let fact_match_set: HashSet<String> = fact_match_ids.iter().map(|id| id.to_lowercase()).collect();
    let mut anchors: Vec<String> = hit_ids.clone();
    anchors.extend(fact_ids.iter().cloned());
    let mut tunnel_ids: Vec<String> = Vec::new();
    let tunnels = coord
        .active_tunnels_touching(handle, &TunnelKind::ALL, &anchors, TunnelReadDirection::Both)
        .map_err(|e| SubstrateError::new("active_tunnels_touching", format!("{e:?}")))?;
    'outer: for tunnel in &tunnels {
        for far in [&tunnel.source_drawer_id, &tunnel.target_drawer_id] {
            let Some(far) = far else { continue };
            if seen.insert(far.to_lowercase()) {
                tunnel_ids.push(far.clone());
                if tunnel_ids.len() >= SCOPED_TUNNEL_CAP {
                    break 'outer;
                }
            }
        }
    }
    let mut scope: Vec<String> = hit_ids.clone();
    scope.extend(fact_ids);
    scope.extend(fact_match_ids);
    scope.extend(tunnel_ids);

    // 2. QUESTION SEARCH inside the scope: the ordinary ranked recall, the
    //    frame carrying the id set beside the caller's filter (and wing).
    //    Full hydration so each match carries its body.
    let mut search_frame = RecallFrame::new(vec![base, Filter::IdIn(scope)]);
    search_frame.hydration_level = HydrationLevel::Full;
    search_frame.limit = Some(safe_limit);
    search_frame.ordering = Ordering::ByEventTimeDesc;
    let search_request = GLKRecallRequest::new(
        search_frame,
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        safe_limit,
        RecallFallbackPolicy::AllowDegraded,
        RecallOrigin::Internal,
    )
    .with_query_text(query)
    .with_door("recall_scoped");
    let result = coord
        .recall_scored(handle, search_request, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    // 3. ROOM NAMES: resolve the distinct parent node ids of the emitted rows
    //    to display names in one GLK call. An id the estate does not know is
    //    absent from the map and yields "". A resolver error propagates as a
    //    SubstrateError under "try_resolve_drawer_node_names".
    let node_names = resolve_room_names(
        coord,
        handle,
        result.hits.iter().map(|hit| hit.drawer.as_ref().map(|d| d.parent_node_id.as_str())),
    )?;
    Ok(result
        .hits
        .iter()
        .filter_map(|hit| {
            let drawer = hit.drawer.as_ref()?;
            let key = drawer.id.to_lowercase();
            let source = if hit_set.contains(&key) {
                "hit"
            } else if fact_set.contains(&key) {
                "fact"
            } else if fact_match_set.contains(&key) {
                "fact-match"
            } else {
                "tunnel"
            };
            Some(ScopedMatch {
                id: drawer.id.clone(),
                room: node_names
                    .get(&drawer.parent_node_id)
                    .map(|(_, room)| room.clone())
                    .unwrap_or_default(),
                content: drawer.content.clone(),
                score: f64::from(hit.score.final_score),
                source: source.to_string(),
                span_hit: hit_span(hit),
            })
        })
        .collect())
}
