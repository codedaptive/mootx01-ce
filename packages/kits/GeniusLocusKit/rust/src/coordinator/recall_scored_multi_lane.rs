//! `EstateCoordinator::recall_scored_multi_lane`: The Hybrid recall (with or without a corpus) and
//! the CorpusOnly recall with a corpus: the locus (Hybrid only), BM25 and Hamming lanes, fused by
//! the lane-list formula (the ordered list merge under `raw`, the Ranker otherwise).
//! Over 150 lines: one method whose lanes share mutable state (the drawer index, the degraded
//! stages, the lexical scope); splitting it means threading that state through new signatures.

use super::*;

impl EstateCoordinator {
    /// The Hybrid recall (with or without a corpus) and the CorpusOnly recall
    /// with a corpus: the locus (Hybrid only), BM25 and Hamming lanes, fused
    /// by the lane-list formula (the ordered list merge under `raw`, the
    /// Ranker otherwise). CorpusOnly with no corpus runs
    /// `recall_scored_corpus_only_without_corpus`; union-best recalls run
    /// `recall_union_best`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn recall_scored_multi_lane(
        estate: &locus_kit::estate::Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        now: i64,
        corpus: Option<Arc<CorpusContentEngine>>,
        vector: Option<Arc<VectorStore>>,
        // The estate's tombstone filter (`live_content_filter`); passed in
        // because this associated function has no coordinator to read it from.
        live: crate::live_content_filter::LiveContentFilter,
        handle: &EstateHandle,
        // Test seam values — consumed once by the caller from cfg(any(test, feature = "test-seams")) RefCells.
        // On the production path these are always None (compiler eliminates the branches).
        force_vector_hamming_error: Option<String>,
        force_embed_error: Option<String>,
        // Fails the extra-id load (`hybrid.getDrawers` / `corpusOnly.getDrawers`).
        force_pool_get_drawers_error: Option<String>,
        // The recall signal log for this estate (recall_signal_log.rs): the
        // path and the run id its query headers carry, None when no log is
        // configured. Passed in because this associated function has no
        // coordinator to read it from.
        signal_log: Option<(String, Option<String>)>,
    ) -> Result<GLKRecallResult, VerbDispatchError> {
        // Merge the estate's PROVISIONED default lane weights
        // (optimizer-owned, manifest key `lane_weights`, JSON of lane key →
        // signed float) into the request shape. Precedence per key:
        // a key explicit in the shape
        // wins; a provisioned key fills; anything else stays 1.0 at the
        // read sites. A provision with no shape materializes a neutral
        // shape carrying only the weights (RecallShape::new defaults are
        // all-neutral, so no other Some-gated behavior changes). Malformed
        // or absent JSON fails quiet to today's flow — a bad provision must
        // degrade to neutral fusion, never break recall.
        let request = Self::with_provisioned_lane_weights(estate, request);
        // Accumulates stage IDs for any lane that degraded (i.e. threw and was
        // recovered rather than propagated).
        let mut degraded_stages: Vec<String> = vec![];
        // Hybrid with no corpus registered runs this path with the locus lane
        // alone: the BM25 lane and both vector lanes need the corpus, so their
        // lists stay empty, and the locus list is fused under the Shape's locus
        // weight like any other lane (Swift recallHybrid).

        // --- Lane 1: Locus (active for Hybrid; skipped for CorpusOnly) ---
        // Rank-normalised: score = (frontier_k - rank) / frontier_k.
        //
        // B-10a: trace rows are written by `recall_scored`'s
        // central writer AFTER fusion; the traced rows are the SELECTED hits
        // the caller receives, with door/composition/lane_ranks attribution.
        // The inner locus frame never sets trace_limit.
        let traced_frame = request.frame.clone();

        let locus_list: Vec<(String, f32)>;
        // The scope-first lexical read's admitted set: the ids the locus lane
        // admits under the whole filter chain, set only when the frame names a
        // wing (lane 2 below).
        let mut lexical_scope: Option<std::collections::HashSet<String>> = None;
        // Mutable: after the candidate set is assembled below, the semantic-lane
        // (BM25/vector) source_ids that the locus lane did not return are
        // pool-loaded into this index through the SAME frame.
        let mut drawer_index: HashMap<String, Drawer>;

        let include_locus = request.mode == GLKRecallMode::Hybrid;
        // A request that carries a question (query text with a corpus to judge
        // it) gets no candidates from the locus lane and no locus vote: time is
        // data on the row, never a weight or a supply. The locus read still
        // runs for the frame's scope and hydration; only its ranked list is
        // dropped. With no corpus registered nothing judges the query, so the
        // locus list stands (Swift recallHybrid's `hybridHasQuestion`).
        let has_query_intent =
            corpus.is_some() && request.query_text.as_deref().is_some_and(|t| !t.is_empty());

        let mut withheld_by_sensitivity;
        if include_locus {
            // collect_all_with_degraded surfaces LocusKit recall internal-read
            // failures for the Hybrid locus lane: a
            // failed locus read names a locus.* stage so a FAILED locus lane is
            // distinguishable from a GENUINE-EMPTY one. Genuine-empty: none.
            let stream = estate.recall(traced_frame, now);
            withheld_by_sensitivity = stream.withheld_by_sensitivity();
            let (all_locus, locus_degraded) = stream.collect_all_with_degraded();
            degraded_stages.extend(locus_degraded);
            // Sort before rank assignment — full set, capped inside stable_locus_rank_rows.
            // The stable sort uses (event_time DESC, content DESC), so the rank does not
            // depend on the order BitmapEvaluator delivered the rows; filed_at never
            // orders. id (UUID) is minted fresh on each import and must NOT be used as a
            // tiebreak. Cap happens AFTER sort so the selected subset is always drawn
            // from the deterministic ordering.
            // Scope-first lexical read (lane 2): under a wing, the admitted
            // rows ARE the scope; capture their ids before the rank-and-cap.
            if names_wing_scope(&request.frame.filter_chain) {
                lexical_scope = Some(all_locus.iter().map(|d| d.id.clone()).collect());
            }
            // The index holds every row the scan admitted; the ranked lane is its capped head.
            let scan_index: HashMap<String, Drawer> = all_locus.iter().map(|d| (d.id.clone(), d.clone())).collect();
            let locus_rows: Vec<Drawer> = stable_locus_rank_rows(all_locus, plan.frontier_k);
            // Rank-normalised locus score from the one ramp definition
            // (`locus_rank_score`): the divisor is the frontier size, never the
            // slice length.
            locus_list = if has_query_intent {
                Vec::new()
            } else {
                locus_rows
                    .iter()
                    .enumerate()
                    .map(|(idx, d)| (d.id.clone(), locus_rank_score(idx, plan.frontier_k)))
                    .collect()
            };
            drawer_index = scan_index;
        } else {
            locus_list = Vec::new();
            // CorpusOnly has no locus lane: every candidate is the corpus and
            // vector lanes' and is loaded by id through the frame below. The frame is
            // scanned only when it names a wing, for the scope-first lexical
            // read (lane 2). Their frame-filter result replaces this zero once
            // those IDs are evaluated.
            withheld_by_sensitivity = 0;
            if names_wing_scope(&request.frame.filter_chain) {
                let admitted: Vec<Drawer> = estate.recall(request.frame.clone(), now).collect_all();
                lexical_scope = Some(admitted.iter().map(|d| d.id.clone()).collect());
            }
            drawer_index = HashMap::new();
        }

        // --- Lane 2: BM25 (active when corpus registered and query_text non-empty) ---
        // Returns (source_id, bm25_score) pairs. source_id == drawer_id per GLK
        // ingest convention (callers ingest with source_id = drawer_id).
        // The Hybrid and CorpusOnly lanes read the lexical list at
        // `plan.frontier_k`. The lexical read at the plan's BM25 depth (`LEXICAL_DEPTH` outside tests) belongs to the
        // union-best fetch (`recall_fetch.rs`), which back-fills the bm25
        // column from it. Content-sort, fusion and the cap happen at the
        // content-sort block below.
        let query_str = request.query_text.as_deref().unwrap_or("").to_string();

        // Single derivation: derive the §8.3 lattice anchor exactly ONCE here
        // (the sketch compilation point) and carry it through to GLKRecallResult.
        // Callers (CognitionKit's PreciseRecall, TemporalRecall) read the anchor
        // off the result — they MUST NOT call query_anchor a second time.
        // None when no corpus is registered (the sketch is compiled only under
        // a corpus, Swift's `hybridSketch?.latticeAnchor`), or when the query
        // is empty or unanchorable (both fields empty).
        let query_lattice_anchor: Option<(String, String)> = if corpus.is_some() && !query_str.is_empty() {
            let (udc, qid) = crate::brain::enrichment_stage::query_anchor(&query_str);
            if udc.is_empty() && qid.is_empty() { None } else { Some((udc, qid)) }
        } else {
            None
        };
        // Scope-first lexical read: when the frame names a wing, the lexical
        // lane ranks the scope's own drawers — the locus lane's admitted rows
        // under the whole filter chain — instead of the estate-wide top
        // lexical depth filtered afterwards, which would leave a small scope
        // empty for a generic query. Without a wing the estate-wide read applies.
        let mut bm25_list: Vec<(String, f32)> = if let Some(ref c) = corpus {
            if !query_str.is_empty() {
                match &lexical_scope {
                    Some(scope) => c.bm25_top_k_by_source_within(
                        &query_str, plan.frontier_k, scope),
                    None => c.bm25_top_k_by_source(&query_str, plan.frontier_k),
                }
                .map_err(|e| crate::composed_recall_verbs::bm25_failure("recall", e))?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // --- Lane 3a: Vector Hamming (Lane A, "random-indexing-v1") ---
        // Requires corpus for embed(); vector store for find_nearest().
        // Score = (256 - hamming_distance) / 256.0.
        //
        // Lane B ("distillation-features-v1", structural fingerprint) is merged into
        // vector_list below using max-score deduplication — a drawer in both lanes
        // keeps the higher Hamming similarity score. Combined, Lane A + Lane B share
        // the weights.vector * 0.5 budget slice.
        //
        // P1 fail-loud contract (SPEC §P1_FAIL_LOUD):
        //   embed failure        → degrade "corpus.embed" (query survives on locus + BM25)
        //   find_nearest failure → degrade "vectorHamming.findNearest" (query survives)
        //   tombstone read failure (LiveReadError::Tombstones) → degrade "corpus.tombstones"
        //                        and leave Lane A empty; no vector stage is named, because
        //                        the store read succeeded and only the filter failed
        //   All are RECOVERABLE: the query returns with fewer signals, not an error throw.
        //   "stage failed" (degraded_stages non-empty) is DISTINGUISHABLE from
        //   "absent evidence" (empty Vec, no matching docs) per gate criterion (3).
        // Both vector lanes (3 and 3b) read through `live`, so a
        // CorpusKit-tombstoned drawer leaves before the cut and the read widens
        // to fill frontier_k.
        let mut vector_list: Vec<(String, f32)> = if let (Some(ref c), Some(ref vs)) = (&corpus, &vector) {
            if !query_str.is_empty() {
                // embed stage — may be forced by a test seam (single-use, already taken
                // from the cfg(any(test, feature = "test-seams")) RefCell by the dispatcher).
                // The seam returns EmbeddingFailed so type inference resolves to
                // Result<engram_lib::Engram, CorpusKitError>, matching c.embed's signature.
                let embed_result = if let Some(ref err_msg) = force_embed_error {
                    Err(corpus_kit::CorpusKitError::EmbeddingFailed(err_msg.clone()))
                } else {
                    c.embed(&query_str)
                };
                match embed_result {
                    Ok(probe) => {
                        let model = c.model_id().to_string();
                        // find_nearest stage — may be forced by a test seam.
                        // The seam returns StoreUnavailable, the error a failed store read
                        // carries through the filter (`LiveReadError::Vector`).
                        // Read at `frontier_k` (GENIUSLOCUSKIT_SPEC Hybrid and
                        // CorpusOnly lanes);
                        // the 4x over-fetch belongs to the union-best fetch.
                        let nearest_result =
                            if let Some(ref err_msg) = force_vector_hamming_error {
                                Err(crate::live_content_filter::LiveReadError::Vector(
                                    synapsekit::SynapseKitError::StoreUnavailable(err_msg.clone())))
                            } else {
                                live.nearest(
                                    vs,
                                    &probe,
                                    &model,
                                    plan.frontier_k,
                                    binary_metric_for(request.recall_shape.as_ref()),
                                )
                            };
                        match nearest_result {
                            Ok(matches) => matches
                                .into_iter()
                                .map(|m| {
                                    // Hamming distance 0..=256 → score 0.0..=1.0. A
                                    // Jaccard match carries its exact similarity in
                                    // `score` (its distance is that similarity mapped
                                    // onto the 0..=256 scale), so the column reads the
                                    // metric's own value.
                                    let score = m.score.map_or(
                                        (256 - m.distance.clamp(0, 256)) as f32 / 256.0, |s| s as f32);
                                    (m.item_id, score)
                                })
                                .collect(),
                            Err(crate::live_content_filter::LiveReadError::Tombstones(_)) => {
                                // The CorpusKit tombstone read failed, not the store read.
                                // Lane A stays empty because its candidates cannot be
                                // filtered, and the failure is named as the tombstone stage,
                                // not the vector stage. Deduplicated: Lane B below can name
                                // the same stage, and the stage is named once.
                                if !degraded_stages.iter().any(|s| s == TOMBSTONE_STAGE) {
                                    degraded_stages.push(TOMBSTONE_STAGE.to_string());
                                }
                                Vec::new()
                            }
                            Err(crate::live_content_filter::LiveReadError::Vector(_)) => {
                                // Stage failed — DEGRADE. Record stage ID so callers can
                                // distinguish "stage failed" from "no matching evidence".
                                degraded_stages.push("vectorHamming.findNearest".to_string());
                                let estate_tag = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
                                glk_emit!(
                                    crate::telemetry::metric_names::VECTOR_HAMMING_DEGRADED,
                                    1.0,
                                    [("estate_id".to_string(), estate_tag)]
                                        .into_iter().collect::<std::collections::HashMap<_, _>>()
                                );
                                Vec::new()
                            }
                        }
                    }
                    Err(_) => {
                        // embed stage failed — DEGRADE. Record stage ID and emit telemetry.
                        degraded_stages.push("corpus.embed".to_string());
                        let estate_tag = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
                        glk_emit!(
                            crate::telemetry::metric_names::CORPUS_EMBED_DEGRADED,
                            1.0,
                            [("estate_id".to_string(), estate_tag)]
                                .into_iter().collect::<std::collections::HashMap<_, _>>()
                        );
                        Vec::new()
                    }
                }
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // --- Lane 3b: Structural fingerprint (Lane B, "distillation-features-v1") ---
        //
        // Queries the per-drawer structural fingerprints the encode rider writes
        // (brain::fingerprint_lane). The probe is computed via
        // DistillationPipeline::query_fingerprint with the capitalization-heuristic
        // default_extractor — the same extractor used at lane write time, so stored
        // and query fingerprints are self-consistent.
        //
        // Dark-lane safety: drawers without a Lane B entry are absent from fp_matches
        // and contribute zero candidates — no penalty relative to fingerprinted drawers.
        // A zero query_fingerprint (query had no structural features) skips this block
        // entirely — same zero-contribution outcome.
        //
        // Hits are merged into vector_list with max-score deduplication: a drawer
        // already returned by Lane A keeps the higher Hamming similarity score.
        // Lane B results therefore only improve, never worsen, any candidate already
        // present from Lane A.
        //
        // Unlike Lane A, Lane B is never covered by the _testForceVectorHammingError
        // seam (that seam is single-use and consumed by Lane A). A failed tombstone
        // read names `corpus.tombstones` and leaves lane B empty, because its
        // candidates cannot be filtered. A vector-store failure leaves lane B empty
        // and names no stage.
        //
        // Lane B runs only with a registered corpus beside the vector store and
        // a non-empty query, as Swift's fingerprint lane reads the hybridSketch
        // compiled under the corpus.
        if !query_str.is_empty() {
            if let (Some(_), Some(ref vs)) = (&corpus, &vector) {
                use substrate_ml::distillation_pipeline::DistillationPipeline;
                let fp = DistillationPipeline::query_fingerprint(
                    &query_str,
                    DistillationPipeline::default_extractor,
                );
                if fp != Engram::ZERO {
                    // At `frontier_k`, as Lane A.
                    let fp_result = live.nearest(
                        vs,
                        &fp,
                        crate::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID,
                        plan.frontier_k,
                        binary_metric_for(request.recall_shape.as_ref()),
                    );
                    if let Err(crate::live_content_filter::LiveReadError::Tombstones(_)) = &fp_result {
                        // Lane B stays empty (the merge below runs only on Ok) and the
                        // stage is named once, as the locus-only and Lane A reads do.
                        if !degraded_stages.iter().any(|s| s == TOMBSTONE_STAGE) {
                            degraded_stages.push(TOMBSTONE_STAGE.to_string());
                        }
                    }
                    if let Ok(fp_matches) = fp_result {
                        // Max-score merge: build id→score from Lane A, then walk Lane B.
                        let mut score_by_id: HashMap<String, f32> = vector_list
                            .iter()
                            .map(|(id, s)| (id.clone(), *s))
                            .collect();
                        // Ordered id list: Lane A order first, Lane B-only appended.
                        let mut ordered_ids: Vec<String> =
                            vector_list.iter().map(|(id, _)| id.clone()).collect();
                        for m in fp_matches {
                            let score =
                                (256 - m.distance.clamp(0, 256)) as f32 / 256.0;
                            if let Some(existing) = score_by_id.get_mut(&m.item_id) {
                                // Already in Lane A — keep higher score.
                                if score > *existing {
                                    *existing = score;
                                }
                            } else {
                                // Lane B only — append to both structures.
                                score_by_id.insert(m.item_id.clone(), score);
                                ordered_ids.push(m.item_id.clone());
                            }
                        }
                        // Rebuild vector_list with updated scores, preserving order.
                        vector_list = ordered_ids
                            .into_iter()
                            .map(|id| {
                                let s = score_by_id.get(&id).copied().unwrap_or(0.0);
                                (id, s)
                            })
                            .collect();
                    }
                    // A vector-store error leaves Lane B empty and names no stage. An
                    // estate with no fingerprint entries returns an empty Ok, so the
                    // merge adds nothing.
                }
            }
        }

        // Hybrid and CorpusOnly run no dense float lane: the dense lane is a
        // union-best lane (`recall_union_best`).

        // --- Candidate set: collect unique IDs from all populated lanes ---
        let mut all_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (id, _) in &locus_list  { all_ids.insert(id.clone()); }
        for (id, _) in &bm25_list   { all_ids.insert(id.clone()); }
        for (id, _) in &vector_list { all_ids.insert(id.clone()); }

        // Pool-load the semantic-lane candidates the locus lane did not return, so
        // they can be scored AND hydrated. The locus lane is capped at frontier_k
        // and ordered ByEventTimeDesc, so `drawer_index` currently holds only the
        // most-recently-captured frontier_k drawers. When many drawers share a
        // capture instant — a bulk palace import files tens of thousands at the same
        // ms — a valid ACTIVE drawer surfaced ONLY by BM25/vector is absent
        // from `drawer_index`, and the active-state hydration filter below would drop
        // it as if it were withdrawn. Load those ids THROUGH THE SAME frame: a truly
        // withdrawn/tombstoned/non-matching drawer stays out of `admissible` and is
        // still correctly dropped, while a valid semantic hit outside the locus
        // window becomes hydratable. Without this load, all semantic recall over a
        // large single-instant import would be dark-holed.
        let extra_ids: Vec<String> = all_ids
            .iter()
            .filter(|id| !drawer_index.contains_key(*id))
            .cloned()
            .collect();
        // `extra_loaded`: every id whose row the load returned, admitted or
        // not. A candidate that loaded but is absent from `drawer_index`
        // failed the frame and is dropped; one that did not load (a failed
        // or partial read) is kept without a drawer (GLK B-16). A failed load
        // records `hybrid.getDrawers` / `corpusOnly.getDrawers` and its
        // counter.
        let mut extra_loaded: std::collections::HashSet<String> = std::collections::HashSet::new();
        if !extra_ids.is_empty() || force_pool_get_drawers_error.is_some() {
            let loaded = match force_pool_get_drawers_error {
                Some(message) => Err(message),
                None => estate.get_drawers_matching_frame(&extra_ids, &request.frame).map_err(|e| e.to_string()),
            };
            match loaded {
                Ok(filtered) => {
                    if request.mode == GLKRecallMode::CorpusOnly {
                        withheld_by_sensitivity = filtered.withheld_by_sensitivity;
                    }
                    extra_loaded = filtered.loaded_ids.iter().cloned().collect();
                    for d in filtered.admissible {
                        drawer_index.insert(d.id.clone(), d);
                    }
                }
                Err(message) => {
                    let (stage, metric) = if request.mode == GLKRecallMode::CorpusOnly {
                        ("corpusOnly.getDrawers", crate::telemetry::metric_names::CORPUS_ONLY_GET_DRAWERS_DEGRADED)
                    } else {
                        ("hybrid.getDrawers", crate::telemetry::metric_names::HYBRID_GET_DRAWERS_DEGRADED)
                    };
                    eprintln!("[GeniusLocusKit] recall_scored: {stage} degraded: {message}");
                    glk_emit!(
                        metric, 1.0,
                        [("estate_id".to_string(), uuid::Uuid::from_bytes(handle.estate_uuid).to_string())]
                            .into_iter().collect::<HashMap<_, _>>()
                    );
                    degraded_stages.push(stage.to_string());
                }
            }
        }

        // Build a content-key map for stable tiebreak sorting before RRF fusion.
        // Without a content tiebreak, equal-BM25-score items receive non-deterministic
        // rank assignments across replay runs (UUID keys vary per-run), causing
        // meanStaleInTopK drift. The map starts with drawer_index content (locus-window
        // items), then extends with frame-admissible non-locus BM25/vector hits.
        //
        // Frame-gating (RD-01 §F2): the non-locus extension uses get_drawers_matching_frame
        // so frame-excluded drawers (e.g. restricted sensitivity) are NOT admitted to the
        // map. When the call succeeds, bm25_list/vector_list are also pre-filtered to
        // admissible-only IDs to prevent frame-excluded items from stealing rank slots
        // before rrfFuseN's limit truncation (slot-stealing oracle, §F2). Locus-lane rows use the content their frame
        // load carried; every other BM25/vector hit is read here at
        // `Full`, whatever the request's level, because the extra-id load above reads
        // them at the frame's level and a `Structured` row carries no body. This map is
        // also the presentation sort's content key below.
        //
        // Collect non-locus IDs as sorted+deduped Vec<String>. HashSet iteration order is
        // per-creation random in Rust's default hasher; a sorted Vec guarantees the
        // get_drawers_matching_frame call is stable across two identical recall runs.
        let locus_ids: std::collections::HashSet<&str> = locus_list.iter().map(|(id, _)| id.as_str()).collect();
        let mut non_index_ids_owned: Vec<String> = bm25_list.iter()
            .map(|(id, _)| id.clone())
            .chain(vector_list.iter().map(|(id, _)| id.clone()))
            .filter(|id| !locus_ids.contains(id.as_str()))
            .collect();
        non_index_ids_owned.sort();
        non_index_ids_owned.dedup();
        let mut locus_content_by_id: HashMap<String, String> = drawer_index
            .iter()
            .filter(|(id, _)| locus_ids.contains(id.as_str()))
            .map(|(id, d)| (id.clone(), d.content.clone()))
            .collect();
        // call_succeeded tracks whether the frame-gated load produced an admissible set.
        // When true, locus_content_by_id = {locus-lane ids} ∪ {filtered.admissible IDs},
        // which is exactly the pre-filter target. When false (degraded), bm25_list/vector_list
        // are NOT pre-filtered, so frame-excluded items can take rank slots.
        let call_succeeded: bool = if !non_index_ids_owned.is_empty() {
            // The tiebreak keys on the body, so this load reads it whatever
            // the request's level.
            let mut tiebreak_frame = request.frame.clone();
            tiebreak_frame.hydration_level = HydrationLevel::Full;
            match estate.get_drawers_matching_frame(&non_index_ids_owned, &tiebreak_frame) {
                Ok(filtered) => {
                    for d in filtered.admissible {
                        locus_content_by_id.insert(d.id.clone(), d.content.clone());
                    }
                    true
                }
                Err(_) => false,
                // degraded: frame-excluded non-locus IDs fall back to id-keyed tiebreak
            }
        } else {
            // No non-locus IDs: bm25_list/vector_list contain only locus-lane items,
            // which are already frame-admissible. Pre-filter is a safe no-op.
            true
        };
        // Pre-filter (CorpusOnly): remove frame-excluded
        // items from bm25_list/vector_list so they cannot steal rank slots before
        // the fusion's limit truncation (RD-01 §F2). After a
        // successful call, locus_content_by_id contains exactly the admissible set;
        // IDs absent from it are frame-excluded items. Degraded path skips the
        // filter to avoid dropping items whose admissibility is unknown. Hybrid
        // fuses the lists as read; a frame-excluded
        // hybrid hit is dropped at the hit build.
        if call_succeeded && request.mode == GLKRecallMode::CorpusOnly {
            bm25_list.retain(|(id, _)| locus_content_by_id.contains_key(id.as_str()));
            vector_list.retain(|(id, _)| locus_content_by_id.contains_key(id.as_str()));
        }
        // Re-sort bm25_list and vector_list with content-keyed tiebreak before
        // building score maps, so equal-score items receive deterministic rank assignments.
        // bm25_list and vector_list were both read at frontier_k; cap
        // to frontier_k after sort.
        bm25_list.sort_by(|a, b| {
            b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let ka = tiebreak_key(locus_content_by_id.get(&a.0).map(|s| s.as_str()), a.0.as_str());
                    let kb = tiebreak_key(locus_content_by_id.get(&b.0).map(|s| s.as_str()), b.0.as_str());
                    ka.cmp(kb)
                })
        });

        bm25_list.truncate(plan.frontier_k);
        vector_list.sort_by(|a, b| {
            b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let ka = tiebreak_key(locus_content_by_id.get(&a.0).map(|s| s.as_str()), a.0.as_str());
                    let kb = tiebreak_key(locus_content_by_id.get(&b.0).map(|s| s.as_str()), b.0.as_str());
                    ka.cmp(kb)
                })
        });
        vector_list.truncate(plan.frontier_k);

        // Build per-id score maps (raw score and rank) for each lane.
        let locus_score_map: HashMap<String, (usize, f32)> = locus_list
            .iter().enumerate().map(|(r, (id, s))| (id.clone(), (r, *s))).collect();
        let bm25_score_map: HashMap<String, (usize, f32)> = bm25_list
            .iter().enumerate().map(|(r, (id, s))| (id.clone(), (r, *s))).collect();
        let vector_score_map: HashMap<String, (usize, f32)> = vector_list
            .iter().enumerate().map(|(r, (id, s))| (id.clone(), (r, *s))).collect();

        // Per-lane rank capture positions in each lane's
        // FINAL ranked candidate list (after the content-deterministic sorts
        // and frontier_k caps above, before fusion).
        let mut lane_ranks: std::collections::HashMap<String, std::collections::HashMap<String, i64>> =
            std::collections::HashMap::new();
        for (idx, (id, _)) in locus_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default()
                .insert("locus".to_string(), (idx + 1) as i64);
        }
        for (idx, (id, _)) in bm25_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default()
                .insert("bm25".to_string(), (idx + 1) as i64);
        }
        for (idx, (id, _)) in vector_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default()
                .insert("hamming".to_string(), (idx + 1) as i64);
        }

        let locus_contributed  = !locus_list.is_empty();
        let bm25_contributed   = !bm25_list.is_empty();
        let vector_contributed = !vector_list.is_empty();

        // --- Scoring paths ---
        //
        // Hybrid and CorpusOnly + Rrf take the weighted reciprocal-rank fusion
        // and the presentation sort; MatrixAware and Discriminative fall back
        // to that fusion in these modes. Hybrid and CorpusOnly
        // + Raw take the ordered list merge: the locus, BM25 and vector
        // lists in that order, dedup by id, `limit`.
        let (manifest_formula, manifest_params) = provisioned_recall_formula(estate, &request.frame);
        let empty_params = HashMap::new();
        // What the signal log scores beside the selected formula: every
        // formula under its own parameters; the lane lists carry no proposal
        // membership, so no technique masks a row.
        let logged_techniques = crate::recall_plan::RecallTechnique::every_formula(
            &manifest_params,
            request.recall_shape.as_ref().map(|s| &s.formula_parameters).unwrap_or(&empty_params));

        // Tuple: (id, final_score, locus_raw, bm25_raw, vec_raw, dense_raw,
        //         field_fit, co_occurrence, temporal, graph, preference).
        #[allow(clippy::type_complexity)]
        let fused_scored: Vec<(String, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>;

        // ────────────────────────────────────────────────────────────
        // RRF / Raw path — Hybrid and CorpusOnly
        // ────────────────────────────────────────────────────────────
        // Scoring-fallback disposition: a requested
        // scoring strategy that is not distinctly implemented in these modes
        // falls back to the RRF/raw formula below and is SURFACED as a named
        // degraded stage so the caller knows the requested scoring was not
        // applied. Rrf and Raw record nothing.
        //   - Hybrid/CorpusOnly + MatrixAware → no matrix pass → rrf fallback
        //   - Hybrid/CorpusOnly + Discriminative → no discrimination pass → rrf fallback
        let estate_tag = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        match (request.mode, request.scoring) {
            (GLKRecallMode::Hybrid, GLKRecallScoring::MatrixAware) => {
                degraded_stages.push("hybrid.matrixAware".to_string());
                glk_emit!(
                    crate::telemetry::metric_names::HYBRID_MATRIX_AWARE_FALLBACK,
                    1.0,
                    [("estate_id".to_string(), estate_tag.clone())]
                        .into_iter().collect::<std::collections::HashMap<_, _>>()
                );
            }
            (GLKRecallMode::CorpusOnly, GLKRecallScoring::MatrixAware) => {
                degraded_stages.push("corpusOnly.matrixAware".to_string());
                glk_emit!(
                    crate::telemetry::metric_names::CORPUS_ONLY_MATRIX_AWARE_FALLBACK,
                    1.0,
                    [("estate_id".to_string(), estate_tag.clone())]
                        .into_iter().collect::<std::collections::HashMap<_, _>>()
                );
            }
            // Discriminative degrades on Hybrid and CorpusOnly (the dense
            // discrimination factor requires the union-best path). Surface the
            // degraded stage so callers know the requested scoring was not applied.
            (GLKRecallMode::Hybrid, GLKRecallScoring::Discriminative) => {
                degraded_stages.push("hybrid.discriminative".to_string());
                glk_emit!(
                    crate::telemetry::metric_names::HYBRID_DISCRIMINATIVE_FALLBACK,
                    1.0,
                    [("estate_id".to_string(), estate_tag.clone())]
                        .into_iter().collect::<std::collections::HashMap<_, _>>()
                );
            }
            (GLKRecallMode::CorpusOnly, GLKRecallScoring::Discriminative) => {
                degraded_stages.push("corpusOnly.discriminative".to_string());
                glk_emit!(
                    crate::telemetry::metric_names::CORPUS_ONLY_DISCRIMINATIVE_FALLBACK,
                    1.0,
                    [("estate_id".to_string(), estate_tag.clone())]
                        .into_iter().collect::<std::collections::HashMap<_, _>>()
                );
            }
            _ => {}
        }

        // Hybrid / CorpusOnly rrf: the Ranker's `rrf` formula over the lane
        // ranks (locus, bm25, hamming — the dense lane is a union-best lane),
        // each lane's reciprocal-rank term scaled by its signed Shape weight
        // (1.0 neutral, 0 excludes the lane so an id it alone listed is
        // dropped, <0 demotes). The rows
        // are in id order; the presentation order is decided below and
        // handed back to the Ranker for the signal log.
        let hybrid_rows = {
            let mut ids: Vec<String> = all_ids.iter().cloned().collect();
            ids.sort();
            let mut rows = crate::recall_ranker::RecallRows::new(ids);
            // The graph and dense lanes are union-best lanes: no ranks here.
            let no_lane: HashMap<String, (usize, f32)> = HashMap::new();
            Self::record_supply_lane_ranks(
                &mut rows, &locus_score_map, &no_lane, &bm25_score_map, &vector_score_map, &no_lane);
            for (i, id) in rows.ids.clone().iter().enumerate() {
                rows.locus[i] = locus_score_map.get(id).map_or(0.0, |&(_, s)| s);
                rows.bm25[i] = bm25_score_map.get(id).map_or(0.0, |&(_, s)| s);
                rows.vector[i] = vector_score_map.get(id).map_or(0.0, |&(_, s)| s);
                // `final` is the score of the FIRST list that holds the id
                // (locus, then BM25, then vector): what the `raw` formula
                // reads and the ordered list merge reports.
                rows.final_score[i] = if let Some(&(_, s)) = locus_score_map.get(id) { s }
                    else if let Some(&(_, s)) = bm25_score_map.get(id) { s }
                    else { vector_score_map.get(id).map_or(0.0, |&(_, s)| s) };
                if locus_score_map.contains_key(id)  { rows.source_mask[i] |= 1 << 0; }
                if bm25_score_map.contains_key(id)   { rows.source_mask[i] |= 1 << 2; }
                if vector_score_map.contains_key(id) { rows.source_mask[i] |= 1 << 3; }
            }
            rows
        };
        // The lane-list formula: the Shape's, else the manifest's, else the
        // scoring strategy's lane-list default (`raw` for Raw scoring, `rrf`
        // otherwise), with its parameter table.
        let lane_formula = request.recall_shape.as_ref().and_then(|s| s.resolved_formula())
            .or(manifest_formula)
            .unwrap_or_else(|| crate::recall_ranker::RecallFormula::lane_list_default(request.scoring));
        let lane_parameters = crate::recall_ranker::parameters(
            lane_formula, &manifest_params,
            request.recall_shape.as_ref().map(|s| &s.formula_parameters).unwrap_or(&empty_params));
        let hybrid_lane_weight = |key: &str| -> f32 {
            request.recall_shape.as_ref().map_or(1.0, |shape| shape.weight(key))
        };
        let hybrid_lanes = ["locus", "bm25", "hamming"];
        // No dense lane runs here, so no per-signal dense cosine is logged.
        let no_dense_signals: HashMap<String, HashMap<String, f32>> = HashMap::new();
        let hybrid_context = crate::recall_ranker::RankContext {
            formula: lane_formula,
            parameters: lane_parameters,
            scoring: request.scoring, query: request.query_text.clone().unwrap_or_default(),
            budget: None, lane_weight: &hybrid_lane_weight, dense_discrimination_factor: 1.0,
            pinned: Vec::new(), rating: Vec::new(),
            rrf_lanes: hybrid_lanes.iter().map(|l| l.to_string()).collect(),
            log_path: signal_log.as_ref().map(|t| t.0.clone()),
            log_run_id: signal_log.as_ref().and_then(|t| t.1.clone()),
            dense_signals: &no_dense_signals,
        };
        let hybrid_scores: Vec<f32> = if lane_formula != crate::recall_ranker::RecallFormula::Raw {
            crate::recall_ranker::score(&hybrid_rows, &hybrid_context)
        } else {
            Vec::new()
        };
        let hybrid_index: HashMap<String, usize> =
            hybrid_rows.ids.iter().enumerate().map(|(i, id)| (id.clone(), i)).collect();
        #[allow(clippy::type_complexity)]
        let mut scored: Vec<(String, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)> = all_ids
            .iter()
            .filter_map(|id| {
                let (locus_rank, locus_raw) = locus_score_map.get(id).copied().unwrap_or((usize::MAX, 0.0));
                let (bm25_rank, bm25_raw)   = bm25_score_map.get(id).copied().unwrap_or((usize::MAX, 0.0));
                let (vec_rank, vec_raw)     = vector_score_map.get(id).copied().unwrap_or((usize::MAX, 0.0));

                let final_score = if lane_formula == crate::recall_ranker::RecallFormula::Raw {
                    // The `raw` formula on Hybrid and CorpusOnly is an
                    // ordered list merge: the locus list,
                    // then the BM25 list, then the vector list, dedup by id,
                    // `prefix(limit)`. No fusion and no lane sum: a hit's
                    // `final` is the score of the first list that holds it
                    // (the locus ramp, the BM25 score, or the Hamming
                    // similarity), and the presentation branch below orders
                    // by (list, rank in that list). Every candidate in these
                    // modes is in one of the three lists (the graph and dense
                    // lanes are union-best lanes), so the trailing `None` is a
                    // guard, never a drop. CorpusOnly has no locus list, so
                    // its merge starts at BM25.
                    if locus_rank < usize::MAX {
                        locus_raw
                    } else if bm25_rank < usize::MAX {
                        bm25_raw
                    } else if vec_rank < usize::MAX {
                        vec_raw
                    } else {
                        return None;
                    }
                } else {
                    // Every other formula (the lane-list default `rrf`, or
                    // the formula a Shape or the manifest names): the Ranker's
                    // score for this id (`hybrid_scores`). MatrixAware and
                    // Discriminative fall back to this path on Hybrid and
                    // CorpusOnly (no matrix or discrimination pass in these
                    // modes) and record their degraded stage above.
                    // Under `rrf` each lane's reciprocal-rank term is scaled
                    // by its signed weight: w=1.0 neutral, w=0 EXCLUDES the
                    // lane (an id whose ONLY source is an excluded lane
                    // receives no term and is DROPPED here), w<0 SUBTRACTS the lane's rank mass.
                    let idx = hybrid_index[id];
                    let voter = hybrid_lanes.iter().any(|lane| {
                        hybrid_lane_weight(lane) != 0.0
                            && hybrid_rows.lane_rank.get(*lane).is_some_and(|r| r[idx] > 0)
                    });
                    if !voter { return None; }
                    hybrid_scores[idx]
                };
                // Trailing zeros: dense, fieldFit, coOccurrence, temporal, graph,
                // preference — no dense lane and no matrix, graph or preference
                // scoring runs in these modes.
                Some((id.clone(), final_score, locus_raw, bm25_raw, vec_raw, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32))
            })
            .collect();

        if lane_formula == crate::recall_ranker::RecallFormula::Raw {
            // Hybrid and CorpusOnly under the `raw` formula: the ordered
            // list merge is the presentation order. Each candidate sorts by
            // the first list that holds it (locus, then BM25, then vector)
            // and by its rank in that list, which is the order the merge
            // appends them in; `limit` truncates that list. No score sort
            // and no 4N tie window: list positions never tie. Every
            // candidate on this path is in one of the three lists (the raw
            // arm above drops the rest), so the trailing key is never
            // reached. The Ranker logs every row with its final rank; this
            // order is its selector.
            let merge_key = |id: &str| -> (u8, usize) {
                if let Some(&(rank, _)) = locus_score_map.get(id) {
                    (0, rank)
                } else if let Some(&(rank, _)) = bm25_score_map.get(id) {
                    (1, rank)
                } else if let Some(&(rank, _)) = vector_score_map.get(id) {
                    (2, rank)
                } else {
                    (3, usize::MAX)
                }
            };
            scored.sort_by_key(|t| merge_key(&t.0));
            scored.truncate(request.limit);
            fused_scored = scored;
            let final_order: Vec<usize> = fused_scored.iter().map(|t| hybrid_index[&t.0]).collect();
            let _ = crate::recall_ranker::rank(&hybrid_rows, &hybrid_context, &logged_techniques, |_| final_order);
        } else {
            // Presentation sort: (score DESC, subject ASC, content key ASC, id ASC).
            // subject is content-derived and deterministic per seed; None
            // subject sorts as "". The content key is the tie-break map's
            // body (`tiebreak_key`: the id when the body is unknown or
            // empty), then the id, so an exact (score, subject) tie is
            // stable across runs: with no locus ramp under a question
            // two hits ranked first and second by
            // different lanes tie exactly on their reciprocal-rank sum, and
            // the content key, then the id.
            scored.sort_by(|a, b| {
                b.1.partial_cmp(&a.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| {
                        let sub_a = drawer_index.get(&a.0)
                            .and_then(|d| d.subject.as_deref()).unwrap_or("");
                        let sub_b = drawer_index.get(&b.0)
                            .and_then(|d| d.subject.as_deref()).unwrap_or("");
                        sub_a.cmp(sub_b)
                    })
                    .then_with(|| {
                        let key_a = tiebreak_key(locus_content_by_id.get(&a.0).map(|s| s.as_str()), a.0.as_str());
                        let key_b = tiebreak_key(locus_content_by_id.get(&b.0).map(|s| s.as_str()), b.0.as_str());
                        key_a.cmp(key_b)
                    })
                    .then_with(|| a.0.cmp(&b.0))
            });
            // WINDOWED TIE RESOLUTION (DECISION_SCORE_TRANSPARENT_ORDERING ruling 1):
            // plan.frontier_k provides the 4N pool for limit ≤ 64.
            let presentation_cut = request.limit.min(scored.len());
            if scored.len() > request.limit {
                let score_at_cut = scored[presentation_cut - 1].1;
                if score_at_cut == scored[presentation_cut].1 {
                    let pool_4n = (request.limit * 4).min(scored.len());
                    let tied_score = score_at_cut;
                    if let Some(break_at) = scored[..pool_4n].iter().position(|(_, s, ..)| *s < tied_score) {
                        scored.truncate(break_at);
                    } else if pool_4n == scored.len() {
                        // Pool fully exhausted: return the whole pool.
                    } else {
                        let tie_start = scored[..pool_4n].iter()
                            .position(|(_, s, ..)| *s == tied_score).unwrap_or(0);
                        scored.truncate(tie_start);
                        degraded_stages.push("tie.nonDeterminate".to_string());
                    }
                } else {
                    scored.truncate(presentation_cut);
                }
            } // else: fewer candidates than limit — keep all.
            fused_scored = scored;
            // The Ranker logs every row with its final rank (0 when not
            // returned); the presentation order above is its selector.
            let final_order: Vec<usize> = fused_scored.iter().map(|t| hybrid_index[&t.0]).collect();
            let _ = crate::recall_ranker::rank(&hybrid_rows, &hybrid_context, &logged_techniques, |_| final_order);
        }

        // Build RecallHits from the fused_scored list.
        //
        // ACTIVE-STATE FILTER (withdrawn/tombstoned must not surface): `drawer_index`
        // is the frame-admissible set — the Hybrid locus scan's rows came from
        // `estate.recall(frame)` and every other candidate was loaded above through
        // the SAME frame (`get_drawers_matching_frame`), which excludes withdrawn/
        // tombstoned/non-matching drawers. A candidate that LOADED but is absent from
        // `drawer_index` failed that frame filter and is dropped; one that did not
        // load (the load failed or returned a partial set) is kept without a drawer,
        // degraded rather than dropped (GLK B-16).
        let hits: Vec<RecallHit> = fused_scored
            .into_iter()
            .filter(|(id, ..)| drawer_index.contains_key(id) || !extra_loaded.contains(id))
            .map(|(id, final_s, locus_s, bm25_s, vec_s, dense_s, ff_s, co_s, t_s, g_s, p_s)| {
                let drawer = drawer_index.get(&id).cloned();
                let mut sources = Vec::new();
                // Attribution: check each candidate-supply lane's score map.
                if locus_contributed  && locus_score_map.contains_key(&id)  { sources.push(RecallEvidencePath::LocusBitmap); }
                if bm25_contributed   && bm25_score_map.contains_key(&id)   { sources.push(RecallEvidencePath::CorpusBm25); }
                if vector_contributed && vector_score_map.contains_key(&id) { sources.push(RecallEvidencePath::VectorHamming); }
                // `sources` names the candidate-SUPPLY lanes only; an empty set falls back to
                // locusBitmap.
                if sources.is_empty() { sources.push(RecallEvidencePath::LocusBitmap); }
                let score = RecallScoreVector {
                    locus: locus_s,
                    bm25: bm25_s,
                    vector: vec_s,
                    field_fit: ff_s,
                    co_occurrence: co_s,
                    temporal: t_s,
                    graph: g_s,
                    preference: p_s,
                    redundancy_penalty: 0.0,
                    final_score: final_s,
                    dense: dense_s,
                    // Hybrid and corpus-only read no span and no cross column.
                    span: f32::NAN,
                    cross: f32::NAN,
                };
                // The explanation is the sorted source raw values: `sources.map(rawValue).sorted()`.
                let mut explanation: Vec<String> =
                    sources.iter().map(|s| s.raw_value().to_string()).collect();
                explanation.sort_unstable();
                RecallHit { id, drawer, sources, score, explanation, span_hit: None }
            })
            .collect();
        Ok(GLKRecallResult {
            request,
            plan,
            // Hybrid and corpus-only compute no union profile and run no dense lane.
            union_profile: None,
            dense_lane_status: None,
            // degraded_stages accumulates stage IDs for any lane that threw and was
            // recovered. Empty on the happy path. "stage failed" (non-empty) is
            // DISTINGUISHABLE from "absent evidence" (empty Vec, no matching docs).
            degraded_stages,
            hits,
            withheld_by_sensitivity,
            lane_ranks,
            // Pre-computed anchor from the sketch compilation block above.
            // Callers must read from here; single-derivation doctrine enforced.
            query_lattice_anchor,
            cross_encoder: None,
            route: None,
        })
    }
}
