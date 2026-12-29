// recall_fetch/run.rs — the fetch stage's `run`: every read the plan names, once, in the
// order the module header lists.
// Over 150 lines: `run` is one function whose stages share its local lists and record, so
// it cannot be cut without a logic edit.

use std::collections::{HashMap, HashSet};

use engram_lib::Engram;
use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;

use crate::coordinator::{
    binary_metric_for, float_metric_for, locus_rank_score, names_wing_scope, stable_locus_rank_rows,
};
use crate::glk_emit;
use crate::handle::EstateHandle;
use crate::live_content_filter::{LiveReadError, TOMBSTONE_STAGE};
use crate::recall::GLKRecallRequest;
use crate::recall_plan::{RecallFetchPlan, RecallSignal, GRAPH_EXPANSION_PER_SOURCE_CAP, GRAPH_EXPANSION_TOTAL_CAP, RECALL_POOL_CEILING};
use crate::recall_pool::admit_recall_pool;
use super::binary_lane_nearest::binary_lane_nearest;
use super::fetch_dense_lane::fetch_dense_lane;
use super::{fetch_delta, FetchSeams, RecallFetched};
/// Names a failed CorpusKit tombstone read: `corpus.tombstones` is recorded once
/// per fetch, and the fetch is marked transient so it is not cached. The caller
/// empties the lane whose candidates could not be filtered.
fn note_tombstone_failure(f: &mut RecallFetched) {
    if !f.degraded_stages.iter().any(|s| s == TOMBSTONE_STAGE) {
        f.degraded_stages.push(TOMBSTONE_STAGE.to_string());
    }
    f.transient_failure = true;
}

/// Run every read the plan names, once (RECALL-PLAN-01 § 3). `request`
/// carries the provisioned lane weights merged into its Shape.
pub fn run(
    plan: &RecallFetchPlan,
    request: &GLKRecallRequest,
    estate: &Estate,
    handle: &EstateHandle,
    now: i64,
    seams: &FetchSeams<'_>,
) -> Result<RecallFetched, crate::coordinator::VerbDispatchError> {
    let corpus = seams.corpus;
    let vector = seams.vector;
    let query_str = request.query_text.as_deref().unwrap_or("").to_string();
    let has_query_intent = corpus.is_some() && !query_str.is_empty();
    let frontier_k = plan.frontier_k;
    let mut f = RecallFetched {
        needs: plan.needs.clone(),
        has_query_intent,
        dense_discrimination_factor: 1.0,
        ..Default::default()
    };
    let estate_tag = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();

    // 1. The frame scan: the locus lane's proposals without a question; under
    //    one only the scope a named scope gives the lexical lane. Without a
    //    question the scan's rows seed the pool; under one they supply nothing
    //    (time never supplies a candidate to a question, ruling 2026-09-28).
    let mut drawer_index: HashMap<String, Drawer> = HashMap::new();
    // The named scope (an `InWing` or `IdIn` predicate): the frame scan's
    // admitted rows, which the lexical lane (2), the Hamming lanes (3) and
    // the dense lane (4) rank instead of the whole estate. The scope is
    // applied BEFORE each lane's top-k, never after it: the estate-wide head
    // of a generic question lies in other wings, so an estate-wide top-k
    // filtered to the scope at the pool load left a scoped recall with few
    // or no semantic candidates.
    let mut named_scope: Option<HashSet<String>> = None;
    if plan.needs.propose.contains(&RecallSignal::Locus) || plan.needs.fill.contains(&RecallSignal::Locus) {
        let stream = estate.recall(request.frame.clone(), now);
        f.reads.frame_scans += 1;
        f.scan_ran = true;
        f.scan_withheld = stream.withheld_by_sensitivity();
        let (mut all_locus, locus_degraded) = stream.collect_all_with_degraded();
        if !locus_degraded.is_empty() { f.transient_failure = true; }
        f.degraded_stages.extend(locus_degraded);
        // Tombstones leave the scan before the named scope is taken and before
        // the rank cut below, so the frontier and the scope hold live drawers
        // only. A failed read admits no row: clearing the scan empties the locus
        // lane and a named scope (`Some(empty)` reads nothing).
        let scan_ids: HashSet<String> = all_locus.iter().map(|d| d.id.clone()).collect();
        match seams.live.removed_among(&scan_ids) {
            Ok(removed) if removed.is_empty() => {}
            Ok(removed) => all_locus.retain(|d| !removed.contains(&d.id)),
            Err(e) => {
                eprintln!("[GeniusLocusKit] recall_union_best: CorpusKit tombstone read degraded on the frame scan: {e:?}");
                all_locus.clear();
                note_tombstone_failure(&mut f);
            }
        }
        if names_wing_scope(&request.frame.filter_chain) {
            named_scope = Some(all_locus.iter().map(|d| d.id.clone()).collect());
        }
        if !has_query_intent {
            let rows = stable_locus_rank_rows(all_locus, frontier_k);
            f.locus_list = rows.iter().enumerate()
                .map(|(idx, d)| (d.id.clone(), locus_rank_score(idx, frontier_k))).collect();
            drawer_index = rows.into_iter().map(|d| (d.id.clone(), d)).collect();
        }
    }

    // The §8.3 lattice anchor, derived once.
    f.query_lattice_anchor = if !query_str.is_empty() {
        let (udc, qid) = crate::brain::enrichment_stage::query_anchor(&query_str);
        if udc.is_empty() && qid.is_empty() { None } else { Some((udc, qid)) }
    } else {
        None
    };

    // 2. The lexical lane at the plan's BM25 depth, scope-first under a named
    // scope: the read takes the depth the plan proposes from, so the two agree.
    let mut bm25_list: Vec<(String, f32)> = match (corpus, query_str.is_empty(), plan.needs.depth.get(&RecallSignal::Bm25)) {
        (Some(c), false, Some(&depth)) => {
            f.reads.lexical_reads += 1;
            match &named_scope {
                Some(scope) => c.bm25_top_k_by_source_within(&query_str, depth, scope),
                None => c.bm25_top_k_by_source(&query_str, depth),
            }
            .map_err(|e| crate::composed_recall_verbs::bm25_failure("recall", e))?
        }
        _ => Vec::new(),
    };

    // 3. The query engram and the Hamming lane (over-fetched 4×: the index's
    //    UUID tie-break at its K-boundary is not stable across imports), then
    //    the structural fingerprint lane merged by max score. Under a named
    //    scope both read only the scope's engrams (`binary_lane_nearest`).
    let metric = binary_metric_for(request.recall_shape.as_ref());
    let mut vector_list: Vec<(String, f32)> = Vec::new();
    if let (Some(c), Some(vs), false) = (corpus, vector, query_str.is_empty()) {
        let embed_result = match &seams.force_embed_error {
            Some(message) => Err(corpus_kit::CorpusKitError::EmbeddingFailed(message.clone())),
            None => { f.reads.query_engram_embeds += 1; c.embed(&query_str) }
        };
        match embed_result {
            Ok(probe) => {
                f.query_probe = Some(probe);
                let model = c.model_id().to_string();
                let nearest = match &seams.force_vector_hamming_error {
                    Some(message) => Err(LiveReadError::Vector(
                        synapsekit::SynapseKitError::StoreUnavailable(message.clone()))),
                    None => {
                        f.reads.binary_nearest_reads += 1;
                        binary_lane_nearest(vs, &seams.live, &probe, &model, frontier_k * 4, metric, named_scope.as_ref())
                    }
                };
                match nearest {
                    Ok(matches) => {
                        vector_list = matches.into_iter().map(|m| {
                            // Hamming similarity `1 − d/256`; a Jaccard match
                            // carries its exact similarity in `score`.
                            let score = m.score.map_or((256 - m.distance.clamp(0, 256)) as f32 / 256.0, |s| s as f32);
                            (m.item_id, score)
                        }).collect();
                    }
                    Err(LiveReadError::Tombstones(_)) => {
                        // The lane's candidates could not be filtered, so the lane
                        // is empty and the stage names the tombstone read, not the
                        // vector store.
                        note_tombstone_failure(&mut f);
                    }
                    Err(LiveReadError::Vector(_)) => {
                        f.degraded_stages.push("vectorHamming.findNearest".to_string());
                        f.transient_failure = true;
                        glk_emit!(
                            crate::telemetry::metric_names::VECTOR_HAMMING_DEGRADED, 1.0,
                            [("estate_id".to_string(), estate_tag.clone())].into_iter().collect::<HashMap<_, _>>()
                        );
                    }
                }
            }
            Err(_) => {
                f.degraded_stages.push("corpus.embed".to_string());
                f.transient_failure = true;
                glk_emit!(
                    crate::telemetry::metric_names::CORPUS_EMBED_DEGRADED, 1.0,
                    [("estate_id".to_string(), estate_tag.clone())].into_iter().collect::<HashMap<_, _>>()
                );
            }
        }
    }
    if !query_str.is_empty() {
        if let Some(vs) = vector {
            use substrate_ml::distillation_pipeline::DistillationPipeline;
            let fp = DistillationPipeline::query_fingerprint(&query_str, DistillationPipeline::default_extractor);
            if fp != Engram::ZERO {
                f.reads.binary_nearest_reads += 1;
                // Lane B dark (no fingerprint rows) is a normal state: no stage.
                let fp_result = binary_lane_nearest(
                    vs, &seams.live, &fp, crate::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID, frontier_k * 4, metric,
                    named_scope.as_ref());
                // A failed tombstone read is named; a vector failure stays silent here.
                if let Err(LiveReadError::Tombstones(_)) = &fp_result {
                    note_tombstone_failure(&mut f);
                }
                if let Ok(fp_matches) = fp_result {
                    // Max-score merge: Lane A order first, Lane B-only appended.
                    let mut score_by_id: HashMap<String, f32> = vector_list.iter().cloned().collect();
                    let mut ordered: Vec<String> = vector_list.iter().map(|(id, _)| id.clone()).collect();
                    for m in fp_matches {
                        let score = (256 - m.distance.clamp(0, 256)) as f32 / 256.0;
                        match score_by_id.get_mut(&m.item_id) {
                            Some(existing) => { if score > *existing { *existing = score; } }
                            None => { score_by_id.insert(m.item_id.clone(), score); ordered.push(m.item_id); }
                        }
                    }
                    vector_list = ordered.into_iter().map(|id| { let s = score_by_id[&id]; (id, s) }).collect();
                }
            }
        }
    }

    // 4. The dense lane per signal, the query embedded once; scope-first
    //    under a named scope.
    let mut dense_list = fetch_dense_lane(request, corpus, &query_str, frontier_k, named_scope.as_ref(), &mut f);

    // 5. The tunnel expansion: from the lexical head under a question, the
    //    browse list without one; bounded per anchor and in total. Discovery
    //    (anchors in order, each anchor's tunnels in filed order, ties by
    //    tunnel id) decides which neighbours the caps keep and their order; the
    //    pool load below drops the ones the frame excludes.
    let mut neighbour_ids: Vec<String> = Vec::new();
    let anchors: Vec<String> = if has_query_intent {
        bm25_list.iter().map(|(id, _)| id.clone()).collect()
    } else {
        f.locus_list.iter().map(|(id, _)| id.clone()).collect()
    };
    if !anchors.is_empty() {
        f.reads.tunnel_reads += 1;
        match estate.active_tunnels_from_sources(&anchors) {
            Ok(tunnels) => {
                let mut by_source: HashMap<String, Vec<(i64, String, String)>> = HashMap::new();
                for t in tunnels {
                    if let (Some(src), Some(tgt)) = (t.source_drawer_id, t.target_drawer_id) {
                        by_source.entry(src).or_default().push((t.filed_at, t.id, tgt));
                    }
                }
                // Each anchor's tunnels in filed order, ties by tunnel id: the
                // read sorts by filed time alone, and two tunnels filed in one
                // instant would otherwise come back in storage order, which
                // decides the caps and the graph ranks.
                for list in by_source.values_mut() { list.sort(); }
                // Tombstoned targets leave before the caps below: a tombstoned
                // neighbour takes no per-anchor or total slot, so the live target
                // filed behind it is kept. A failed read admits no neighbour.
                let targets: HashSet<String> = by_source.values()
                    .flat_map(|list| list.iter().map(|(_, _, tgt)| tgt.clone()))
                    .collect();
                match seams.live.removed_among(&targets) {
                    Ok(removed) if removed.is_empty() => {}
                    Ok(removed) => {
                        for list in by_source.values_mut() {
                            list.retain(|(_, _, tgt)| !removed.contains(tgt));
                        }
                    }
                    Err(e) => {
                        eprintln!("[GeniusLocusKit] recall_union_best: CorpusKit tombstone read degraded on graph expansion: {e:?}");
                        by_source.clear();
                        note_tombstone_failure(&mut f);
                    }
                }
                let mut seen: HashSet<String> = HashSet::new();
                'sources: for anchor in &anchors {
                    if let Some(targets) = by_source.get(anchor) {
                        let mut taken = 0usize;
                        for (_, _, tgt) in targets {
                            if neighbour_ids.len() >= GRAPH_EXPANSION_TOTAL_CAP { break 'sources; }
                            if taken >= GRAPH_EXPANSION_PER_SOURCE_CAP { break; }
                            if seen.insert(tgt.clone()) {
                                neighbour_ids.push(tgt.clone());
                                taken += 1;
                            }
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("[GeniusLocusKit] recall_union_best: graph expansion active_tunnels_from_sources degraded: {e:?}");
                f.degraded_stages.push("graph.active_tunnels_from_sources".to_string());
                f.transient_failure = true;
            }
        }
    }

    // 6. The pool (GENIUSLOCUSKIT_SPEC "Pool ceiling"): every
    //    distinct proposal of every lane before the presentation caps (the
    //    locus slice, the graph neighbours, the lexical list to its depth,
    //    the Hamming list over-fetched 4x, the dense lane), bounded only by
    //    RECALL_POOL_CEILING, a denial-of-service guard that never binds in
    //    normal use; a drop at it is deterministic (recall_pool) and logged,
    //    never silent. Loaded once through the frame at `Structured`, no body
    //    read. The load decides admissibility before the lanes are ranked: a
    //    frame-excluded row leaves the lexical and Hamming lists, so it takes
    //    no lane rank and no cap slot. A failed load leaves admissibility
    //    unknown: no list is filtered and no row is dropped for it (LocusKit
    //    B-12, GLK B-16).
    // Tombstone filter before admission: every lane's candidates leave here
    // first, so the pool ceiling, the lane ranks and the caps all see live
    // drawers. The locus and graph lanes are LocusKit reads and carry
    // CorpusKit-tombstoned drawers; the lexical, Hamming and dense lanes are
    // filtered here as well, so no lane depends on how its own read treats
    // tombstones. A failed read empties the candidates (the lanes degrade,
    // and no id is served without the check).
    let candidates: HashSet<String> = f.locus_list.iter().map(|(id, _)| id.clone())
        .chain(neighbour_ids.iter().cloned())
        .chain(bm25_list.iter().map(|(id, _)| id.clone()))
        .chain(vector_list.iter().map(|(id, _)| id.clone()))
        .chain(dense_list.iter().map(|(id, _)| id.clone()))
        .collect();
    match seams.live.removed_among(&candidates) {
        Ok(removed) if removed.is_empty() => {}
        Ok(removed) => {
            f.locus_list.retain(|(id, _)| !removed.contains(id));
            neighbour_ids.retain(|id| !removed.contains(id));
            bm25_list.retain(|(id, _)| !removed.contains(id));
            vector_list.retain(|(id, _)| !removed.contains(id));
            dense_list.retain(|(id, _)| !removed.contains(id));
            drawer_index.retain(|id, _| !removed.contains(id));
        }
        Err(e) => {
            eprintln!("[GeniusLocusKit] recall_union_best: CorpusKit tombstone read degraded: {e:?}");
            f.locus_list.clear();
            neighbour_ids.clear();
            bm25_list.clear();
            vector_list.clear();
            dense_list.clear();
            drawer_index.clear();
            note_tombstone_failure(&mut f);
        }
    }

    let locus_order: Vec<String> = f.locus_list.iter().map(|(id, _)| id.clone()).collect();
    // The graph lane proposes its neighbours in discovery order; it ranks
    // only the ones the load admits (below).
    let graph_order: Vec<String> = neighbour_ids.clone();
    let admission = admit_recall_pool(&locus_order, &graph_order, &bm25_list, &vector_list, &dense_list, RECALL_POOL_CEILING);
    if let Some(line) = admission.log_line() {
        eprintln!("[GeniusLocusKit] recall_union_best: {line}");
    }
    f.pool_ceiling_dropped = admission.dropped.len();
    let mut pool: HashSet<String> = HashSet::new();
    for id in locus_order.iter().chain(graph_order.iter())
        .chain(bm25_list.iter().map(|(id, _)| id))
        .chain(vector_list.iter().map(|(id, _)| id))
        .chain(dense_list.iter().map(|(id, _)| id))
    {
        if admission.admits(id) { pool.insert(id.clone()); }
    }
    let mut extra: Vec<String> = pool.iter().filter(|id| !drawer_index.contains_key(*id)).cloned().collect();
    extra.sort();
    f.pool_load_succeeded = true;
    if !extra.is_empty() {
        f.reads.pool_loads += 1;
        f.reads.rows_loaded += extra.len();
        let mut pool_frame = request.frame.clone();
        pool_frame.hydration_level = locus_kit::filter::HydrationLevel::Structured;
        let forced = seams.force_pool_get_drawers_error.clone();
        let loaded = match forced {
            Some(message) => Err(message),
            None => estate.get_drawers_matching_frame(&extra, &pool_frame).map_err(|e| e.to_string()),
        };
        match loaded {
            Ok(filtered) => {
                f.pool_withheld = filtered.withheld_by_sensitivity;
                for d in filtered.admissible { drawer_index.insert(d.id.clone(), d); }
            }
            Err(message) => {
                eprintln!("[GeniusLocusKit] recall_union_best: pool.getDrawers degraded: {message}");
                glk_emit!(
                    crate::telemetry::metric_names::POOL_GET_DRAWERS_DEGRADED, 1.0,
                    [("estate_id".to_string(), estate_tag.clone())].into_iter().collect::<HashMap<_, _>>()
                );
                f.degraded_stages.push("pool.getDrawers".to_string());
                f.transient_failure = true;
                f.pool_load_succeeded = false;
            }
        }
    }
    if f.pool_load_succeeded {
        bm25_list.retain(|(id, _)| drawer_index.contains_key(id.as_str()));
        vector_list.retain(|(id, _)| drawer_index.contains_key(id.as_str()));
        // The graph lane: the admitted neighbours (the rows `drawer_index`
        // holds: the pool load's admissible rows and the browse rows the scan
        // admitted) in discovery order, ranked densely, so an excluded
        // neighbour shifts no admitted one's rank. A fixed 0.5: proximity through
        // a known edge, weaker than a direct bitmap rank. A failed load leaves
        // the lane empty.
        for (rank, id) in neighbour_ids.iter().filter(|id| drawer_index.contains_key(*id)).enumerate() {
            f.graph_score_map.insert(id.clone(), (rank, 0.5));
        }
    }

    // The content tie-break, tied rows only. Each lane list is sorted by
    // score, ties by content (the brute-force indexes' UUID tie-break is not
    // stable across imports); a row needs its content only when its score
    // equals another row's in the same list, so only those rows' bodies are
    // read, through the frame at `Full`, in one batched read. The locus
    // scan's rows key on the content they carry. A row without known content
    // (a failed read) is keyed by its id.
    let locus_ids: HashSet<&String> = f.locus_list.iter().map(|(id, _)| id).collect();
    let mut tie_content: HashMap<String, String> = f.locus_list.iter()
        .filter_map(|(id, _)| drawer_index.get(id).map(|d| (id.clone(), d.content.clone())))
        .collect();
    let mut tied: Vec<String> = [&bm25_list, &vector_list, &dense_list].into_iter()
        .flat_map(|list| tied_ids(list))
        .filter(|id| !locus_ids.contains(id))
        .collect();
    tied.sort();
    tied.dedup();
    if !tied.is_empty() {
        let mut tie_frame = request.frame.clone();
        tie_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
        if let Ok(filtered) = estate.get_drawers_matching_frame(&tied, &tie_frame) {
            f.reads.tie_content_loads += 1;
            f.reads.rows_loaded += tied.len();
            for d in filtered.admissible { tie_content.insert(d.id, d.content); }
        }
    }
    let by_score_then_content = |a: &(String, f32), b: &(String, f32)| {
        b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| {
            let ka = tie_content.get(&a.0).map_or(a.0.as_str(), String::as_str);
            let kb = tie_content.get(&b.0).map_or(b.0.as_str(), String::as_str);
            ka.cmp(kb)
        })
    };
    // The lexical list to its full depth gives every row's lexical score and
    // rank; then the caps: BM25 and Hamming to `frontier_k`, the dense lane
    // as its own read capped it. The pool keeps every row the caps cut.
    bm25_list.sort_by(by_score_then_content);
    for (index, (id, score)) in bm25_list.iter().enumerate() {
        f.lexical_score_by_id.entry(id.clone()).or_insert(*score);
        f.lexical_rank_by_id.entry(id.clone()).or_insert(index + 1);
    }
    // The BM25 list is cut at the recall effort level's cap (frontier_k at
    // low, the cap before the setting); the other lanes at frontier_k.
    bm25_list.truncate(plan.fetch_key.bm25_list_cap);
    vector_list.sort_by(by_score_then_content);
    vector_list.truncate(frontier_k);
    dense_list.sort_by(by_score_then_content);
    f.bm25_list = bm25_list;
    f.vector_list = vector_list;
    f.dense_list = dense_list;
    let mut sorted_ids: Vec<String> = pool.into_iter().collect();
    sorted_ids.sort();
    f.sorted_ids = sorted_ids;
    f.drawer_index = drawer_index;

    // 7. The fills: engrams of the rows the Hamming lane did not list, in one
    //    batched read; dense payloads of the rows the dense lane did not list,
    //    one batched read per signal against the embeddings made above.
    let vector_ids: HashSet<&String> = f.vector_list.iter().map(|(id, _)| id).collect();
    let dense_ids: HashSet<&String> = f.dense_list.iter().map(|(id, _)| id).collect();
    if let (Some(_), Some(vs), Some(c)) = (f.query_probe.as_ref(), vector, corpus) {
        let unfilled: Vec<String> = f.sorted_ids.iter().filter(|id| !vector_ids.contains(id)).cloned().collect();
        if !unfilled.is_empty() {
            f.reads.engram_batch_reads += 1;
            if let Ok(payloads) = vs.vectors_for_item_ids(&unfilled, &c.model_id(), 0) {
                for (id, payload) in payloads {
                    if let Ok(engram) = payload.as_engram() { f.engram_by_id.insert(id, engram); }
                }
            }
        }
    }
    if let (Some(c), false) = (corpus, query_str.is_empty()) {
        let unfilled: Vec<String> = f.sorted_ids.iter().filter(|id| !dense_ids.contains(id)).cloned().collect();
        if !unfilled.is_empty() {
            f.reads.dense_fill_calls += 1;
            f.dense_fill = c.float_similarity_per_signal_embedded(
                &f.query_embeddings, &unfilled, float_metric_for(request.recall_shape.as_ref()));
            f.reads.dense_fill_signal_batches +=
                f.dense_fill.iter().filter(|(m, _)| f.query_embeddings.contains_key(m)).count();
        }
    }
    fetch_delta(&plan.needs, request, estate, seams.span_source, seams.preferences, &mut f)?;
    Ok(f)
}

/// The ids of `list` whose score compares equal to another entry's: the rows
/// the content tie-break orders. Equal values group together (0.0 with
/// -0.0); a NaN compares equal to every score, so a list holding one has
/// every row tied.
fn tied_ids(list: &[(String, f32)]) -> Vec<String> {
    if list.iter().any(|(_, s)| s.is_nan()) {
        return list.iter().map(|(id, _)| id.clone()).collect();
    }
    let key = |s: f32| if s == 0.0 { 0u32 } else { s.to_bits() };
    let mut entries: HashMap<u32, usize> = HashMap::new();
    for (_, s) in list { *entries.entry(key(*s)).or_default() += 1; }
    list.iter().filter(|(_, s)| entries[&key(*s)] > 1).map(|(id, _)| id.clone()).collect()
}
