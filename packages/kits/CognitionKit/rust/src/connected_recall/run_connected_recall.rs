//! The connected-recall recipe's entry point. Over 150 lines: it is one function whose stages share local state.

use std::collections::{HashMap, HashSet};

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use substrate_ml::random_walks::RandomWalks;
use substrate_types::fnv;
use substrate_types::row::RowId;
use uuid::Uuid;

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::{resolve_room_names, span_hits_by_id};

use super::{ConnectedMatch, CONNECTED_DEFAULT_RESTART, CONNECTED_DEFAULT_SEEDS};

const MAX_WALK_STEPS: usize = 50_000;

/// Runs connected recall. Deterministic for fixed inputs: walk RNG seeds
/// derive from the seed drawer ids (FNV-64), never a clock.
#[allow(clippy::too_many_arguments)]
pub fn run_connected_recall(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    wing: &str,
    filter: Filter,
    limit: usize,
    steps: usize,
    now: i64,
) -> Result<Vec<ConnectedMatch>, RecipeRunError> {
    let safe_limit = limit.max(1);
    // Walk length per anchor, clamped to [1, MAX_WALK_STEPS].
    let safe_steps = steps.clamp(1, MAX_WALK_STEPS);
    let pool = safe_limit.max(20);

    // 1. ANCHOR: the high-recall scored grab that PreciseRecall uses. Hydration
    //    is Full, so every anchor's body rides along in this one scored recall
    //    and no anchor needs a second read. Only walk-only ids, which this grab
    //    does not return, are hydrated afterwards (step 5).
    let frame = RecallFrame {
        filter_chain: vec![filter.clone()],
        hydration_level: HydrationLevel::Full,
        limit: Some(pool),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: Some(safe_limit),
    };
    let request = GLKRecallRequest {
        frame,
        mode: GLKRecallMode::UnionBest,
        scoring: GLKRecallScoring::Raw,
        limit: pool,
        fallback: RecallFallbackPolicy::AllowDegraded,
        query_text: Some(query.to_string()),
        trace_limit: Some(safe_limit),
        origin: genius_locus_kit::recall::RecallOrigin::Internal,
        recall_shape: None,
        // The door this recipe serves. Trace rows and the signal log file name
        // carry it. Composition stays None on an internal-origin request.
        door: Some("recall_connected".to_string()),
        composition: None,
        frontier_k: None,
        // GENIUSLOCUSKIT_SPEC § 11.18 (anomalous-flag admission gate): internal recall — no anomalous-flag filter applied.
        anomalous_filter: None,
        chest_diversity: None,
        // Sub-span scoring is an additive-cost stage this recipe does not
        // request. Callers name the switch explicitly.
        sub_span_scoring: genius_locus_kit::recall::GLKSubSpanScoring::Off,
        rerank_directive: None,
    };
    let anchor = coord
        .recall_scored(handle, request, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    // Span hit by id for the anchor hits; walk-only ids have no recall hit.
    let span_hits = span_hits_by_id(&anchor.hits);
    // id → (content, parent_node_id) for anchor hits (bodies pre-fetched).
    let mut anchor_ids: Vec<String> = Vec::new();
    let mut body_by_id: HashMap<String, (String, String)> = HashMap::new();
    for hit in &anchor.hits {
        if let Some(d) = &hit.drawer {
            anchor_ids.push(d.id.clone());
            body_by_id.insert(d.id.clone(), (d.content.clone(), d.parent_node_id.clone()));
        }
    }

    // 2. GRAPH: tunnels (validated, wing-scoped read) ∪ associations (pending
    //    review, estate-wide), both directions, drawer-endpoint edges only.
    let mut adjacency: HashMap<RowId, Vec<RowId>> = HashMap::new();
    let add_edge =
        |a: &Option<String>, b: &Option<String>, adj: &mut HashMap<RowId, Vec<RowId>>| {
            let (Some(a_str), Some(b_str)) = (a, b) else { return };
            let (Ok(a_id), Ok(b_id)) = (Uuid::parse_str(a_str), Uuid::parse_str(b_str)) else {
                return;
            };
            adj.entry(RowId(a_id.as_u128())).or_default().push(RowId(b_id.as_u128()));
            adj.entry(RowId(b_id.as_u128())).or_default().push(RowId(a_id.as_u128()));
        };
    if !wing.is_empty() {
        let tunnels = coord
            .recall_tunnels(handle, wing)
            .map_err(|e| SubstrateError::new("recall_tunnels", format!("{e:?}")))?;
        for t in &tunnels {
            add_edge(&t.source_drawer_id, &t.target_drawer_id, &mut adjacency);
        }
    }
    let associations = coord
        .recall_associations(handle)
        .map_err(|e| SubstrateError::new("recall_associations", format!("{e:?}")))?;
    for a in &associations {
        add_edge(&a.source_drawer_id, &a.target_drawer_id, &mut adjacency);
    }

    // 3. DIFFUSION — one walk per anchor seed, visit counts summed. A seed
    //    with no edges contributes nothing; a structureless estate degrades
    //    to the plain anchor ranking, never below it.
    let mut visit_totals: HashMap<RowId, u64> = HashMap::new();
    for seed_id in anchor_ids.iter().take(CONNECTED_DEFAULT_SEEDS) {
        let Ok(seed_uuid) = Uuid::parse_str(seed_id) else { continue };
        let seed_row = RowId(seed_uuid.as_u128());
        if !adjacency.contains_key(&seed_row) {
            continue;
        }
        let visits = RandomWalks::walk_with_restart(
            seed_row,
            safe_steps,
            CONNECTED_DEFAULT_RESTART,
            fnv::hash64(seed_id),
            &adjacency,
        );
        for (row, count) in visits {
            *visit_totals.entry(row).or_insert(0) += count;
        }
    }
    // Rank walk hits by summed visits, deterministic tie-break by id.
    let mut walk_ranked: Vec<(RowId, u64)> = visit_totals.into_iter().collect();
    walk_ranked.sort_by(|a, b| b.1.cmp(&a.1).then(Uuid::from_u128(a.0.0).to_string().cmp(&Uuid::from_u128(b.0.0).to_string())));
    // Lowercase UUID strings match the storage representation LocusKit writes.
    // Converting RowIds with to_string() (not to_uppercase()) keeps the IDs
    // keyed into body_by_id and the anchor id set.
    let walk_ids: Vec<String> = walk_ranked.iter().map(|(r, _)| Uuid::from_u128(r.0).to_string()).collect();

    // 4. FUSION: RRF (k = 60) over the two ranked lists. Both lanes are
    //    relevance-bearing (scored similarity and structural reachability), so
    //    they carry equal weight.
    let mut score: HashMap<String, f64> = HashMap::new();
    for (rank, id) in anchor_ids.iter().enumerate() {
        *score.entry(id.clone()).or_insert(0.0) += 1.0 / (60.0 + rank as f64 + 1.0);
    }
    for (rank, id) in walk_ids.iter().enumerate() {
        *score.entry(id.clone()).or_insert(0.0) += 1.0 / (60.0 + rank as f64 + 1.0);
    }
    let mut fused: Vec<(String, f64)> = score.into_iter().collect();
    fused.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let fused_ids: Vec<String> = fused.into_iter().take(safe_limit).map(|(id, _)| id).collect();

    // 5. HYDRATE walk-only survivors through the normal RecallFrame boundary,
    //    carrying the CALLER's filter as the anchor recall does. Both paths gate
    //    identically: filter:"exportable" must never surface a non-exportable
    //    drawer just because a tunnel reaches it from an exportable anchor.
    //    BitmapEvaluator::insert_defaults adds each default axis only when the
    //    chain lacks it, so the caller filter stays in force. Graph edges can
    //    outlive a drawer's visibility, so a raw corpus lookup here would
    //    disclose tombstoned, sensitive, or filtered rows. Hydration goes
    //    through the GLK verb `get_drawers_matching_frame`, which returns only
    //    the admissible drawers; a hydration error (a refused or corrupt read)
    //    propagates as a SubstrateError under "get_drawers_matching_frame".
    //    Every anchor id already has a body (step 1 records an anchor only with
    //    its drawer), so only walk-only ids are hydrated here; one the caller
    //    filter does not admit stays without a body and is dropped below.
    let walk_set: HashSet<&String> = walk_ids.iter().collect();
    let anchor_set: HashSet<&String> = anchor_ids.iter().collect();
    let needs_bodies: Vec<String> = fused_ids
        .iter()
        .filter(|id| !body_by_id.contains_key(*id))
        .cloned()
        .collect();
    if !needs_bodies.is_empty() {
        let mut frame = RecallFrame::new(vec![filter]);
        frame.hydration_level = HydrationLevel::Full;
        let found = coord
            .get_drawers_matching_frame(handle, &needs_bodies, &frame)
            .map_err(|e| SubstrateError::new("get_drawers_matching_frame", format!("{e:?}")))?;
        for d in found {
            body_by_id.insert(d.id.clone(), (d.content.clone(), d.parent_node_id.clone()));
        }
    }

    // 6. ROOM NAMES: resolve the distinct parent node ids of the emitted rows
    //    to display names in one GLK call, the rule NeuronKit
    //    `ReductionCandidate::from_hit` applies. An id the estate does not know
    //    is absent from the map and yields "". A resolver error propagates as a
    //    SubstrateError under "try_resolve_drawer_node_names".
    let node_names = resolve_room_names(
        coord,
        handle,
        fused_ids
            .iter()
            .map(|id| body_by_id.get(id).map(|(_, node)| node.as_str())),
    )?;

    // Only ids with a body are emitted: a walk-only id the caller filter
    // excluded is dropped, never emitted with empty content (SPEC § 4.13 step 5).
    Ok(fused_ids
        .into_iter()
        .filter_map(|id| {
            let (content, node) = body_by_id.get(&id).cloned()?;
            let in_anchor = anchor_set.contains(&id);
            let in_walk = walk_set.contains(&id);
            let source = if in_anchor && in_walk {
                "both"
            } else if in_anchor {
                "anchor"
            } else {
                "walk"
            };
            let room = node_names.get(&node).map(|(_, r)| r.clone()).unwrap_or_default();
            Some(ConnectedMatch {
                span_hit: span_hits.get(&id).cloned(),
                id,
                room,
                content,
                source: source.to_string(),
            })
        })
        .collect())
}
