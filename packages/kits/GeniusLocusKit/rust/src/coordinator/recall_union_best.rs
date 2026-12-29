//! `EstateCoordinator::recall_union_best`: The union-best recall (RECALL-PLAN-01): PLAN the needs
//! of the request's technique (`RecallFetchPlan`), FETCH every read they name once
//! (`recall_fetch::run`, or the per-handle cache when a call with the same fetch key ran within the
//! window and nothing was written since), COMPUTE the rows from the fetched record, and SELECT with
//! the Ranker and the greedy MMR.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// The union-best recall (RECALL-PLAN-01): PLAN the needs of the request's
    /// technique (`RecallFetchPlan`), FETCH every read they name once
    /// (`recall_fetch::run`, or the per-handle cache when a call with the same
    /// fetch key ran within the window and nothing was written since),
    /// COMPUTE the rows from the fetched record, and SELECT with the Ranker and
    /// the greedy MMR. This port's rows are the union of the lane lists before
    /// their caps, in id order; the cross column (5.95), the back-fill (5.85)
    /// and the span column (5.9) fill them; `MatrixAware` scores the weighted
    /// pipeline (matrix, graph, preference, sub-span, budget) and every other
    /// scoring the normalised lane-max `final`, both through the Ranker.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn recall_union_best(
        &self,
        estate: &locus_kit::estate::Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        now: i64,
        handle: &EstateHandle,
        force_vector_hamming_error: Option<String>,
        force_embed_error: Option<String>,
        force_pool_get_drawers_error: Option<String>,
        signal_log: Option<(String, Option<String>)>,
        cross_limits: Option<CrossEncoderLimits>,
        recall_settings: crate::recall_settings::RecallSettings,
        routed_request: &GLKRecallRequest,
    ) -> Result<GLKRecallResult, VerbDispatchError> {
        let request = Self::with_provisioned_lane_weights(estate, request);
        let corpus = self.corpus_kits.get(handle);
        let vector = self.vector_stores.get(handle);
        // Read before the fetch cache below: the first read after the lane
        // went off bumps the recall generation, so a cached fetch from the
        // live lane is not served.
        let span_source = self.span_rerank_source(handle);
        let matrix_tier = self.matrix_tier(handle);
        let graph_cache = self.graph_caches.get(handle).cloned();
        let preference_store = self.preference_stores.get(handle).cloned();

        // PLAN and FETCH. A cached record serves the call when its key matches
        // and the generation is unchanged; the call then fetches only the cells
        // it lacks. A consumed test seam fires inside a read, so such a call
        // neither reads from nor writes to the cache.
        // The BM25 list cap follows the recall effort level (frontier_k at low).
        let bm25_list_cap = crate::recall_settings::bm25_list_cap(recall_settings.effective_effort(), plan.frontier_k);
        let fetch_plan = self.plan_union_best(handle, estate, &request, plan.frontier_k, bm25_list_cap);
        let key = fetch_plan.fetch_key.clone();
        let generation = self.recall_generations.borrow().get(handle).copied().unwrap_or(0);
        let cacheable = force_vector_hamming_error.is_none() && force_embed_error.is_none()
            && force_pool_get_drawers_error.is_none();
        let cached = if cacheable {
            self.recall_fetch_caches.borrow().get(handle).and_then(|c| c.lookup(&key, generation, now).cloned())
        } else {
            None
        };
        let preferences = self.preference_table(handle).ok();
        let seams = crate::recall_fetch::FetchSeams {
            corpus, vector, span_source: span_source.as_ref(), preferences: preferences.as_ref(), force_vector_hamming_error, force_embed_error,
            force_pool_get_drawers_error, live: self.live_content_filter(handle),
        };
        let (mut f, storable) = match cached {
            Some(mut record) => {
                record.reads = crate::recall_fetch::RecallReadCounts::default();
                crate::recall_fetch::fetch_delta(&fetch_plan.needs, &request, estate, span_source.as_ref(), preferences.as_ref(), &mut record)?;
                (record, true)
            }
            None => {
                // A record is kept only when the corpus encode drain was idle
                // at fetch time: a job already queued lands its vectors
                // without a write verb, and a later call must see them.
                let idle = match corpus {
                    Some(c) => c.ingest_queue_depth().is_ok_and(|(pending, in_flight)| pending == 0 && in_flight == 0),
                    None => true,
                };
                (crate::recall_fetch::run(&fetch_plan, &request, estate, handle, now, &seams)?, cacheable && idle)
            }
        };

        let mut degraded_stages: Vec<String> = fetch_plan.degraded_stages.clone();
        degraded_stages.extend(f.degraded_stages.iter().cloned());
        let mut sub_span_unscored: HashSet<String> = HashSet::new();
        let query_str = request.query_text.as_deref().unwrap_or("").to_string();
        let estate_tag = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        // The dense signals that were dark for this question, counted on every
        // call (a cached record's included).
        for (reason, model_id) in &f.dense_dark_signals {
            glk_emit!(
                crate::telemetry::metric_names::DENSE_LANE_DARK, 1.0,
                [("estate_id".to_string(), estate_tag.clone()), ("reason".to_string(), reason.clone()),
                 ("model_id".to_string(), model_id.clone())].into_iter().collect::<HashMap<_, _>>()
            );
        }
        let chest_diversity = match request.chest_diversity {
            Some(flag) => flag,
            None => f.chest_diversity_preference.as_deref() == Some(EstatePreferenceValue::On.as_str()),
        };

        // Per-lane score maps: (0-based position, score) in each lane's final list.
        let to_map = |list: &[(String, f32)]| -> HashMap<String, (usize, f32)> {
            list.iter().enumerate().map(|(r, (id, s))| (id.clone(), (r, *s))).collect()
        };
        let locus_score_map = to_map(&f.locus_list);
        let bm25_score_map = to_map(&f.bm25_list);
        let vector_score_map = to_map(&f.vector_list);
        let dense_score_map = to_map(&f.dense_list);
        let graph_score_map = f.graph_score_map.clone();
        let drawer_index = &f.drawer_index;
        let ordered_ids = f.sorted_ids.clone();
        let count = ordered_ids.len();

        // Each lane's 1-based position (`GLKRecallResult.lane_ranks`).
        let mut lane_ranks: HashMap<String, HashMap<String, i64>> = HashMap::new();
        for (idx, (id, _)) in f.locus_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default().insert("locus".to_string(), (idx + 1) as i64);
        }
        for (id, (rank, _)) in &graph_score_map {
            lane_ranks.entry(id.clone()).or_default().insert("graph".to_string(), (*rank + 1) as i64);
        }
        for (idx, (id, _)) in f.bm25_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default().insert("bm25".to_string(), (idx + 1) as i64);
        }
        for (idx, (id, _)) in f.vector_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default().insert("hamming".to_string(), (idx + 1) as i64);
        }
        for (idx, (id, _)) in f.dense_list.iter().enumerate() {
            lane_ranks.entry(id.clone()).or_default().insert("dense".to_string(), (idx + 1) as i64);
        }
        let locus_contributed = !f.locus_list.is_empty();
        let graph_contributed = !graph_score_map.is_empty();
        let bm25_contributed = !f.bm25_list.is_empty();
        let vector_contributed = !f.vector_list.is_empty();
        let dense_contributed = !f.dense_list.is_empty();

        // The selected technique's formula and parameters (the Shape's, else
        // the door's nibble, else the manifest's, else the scoring default).
        let resolved_formula = fetch_plan.selected_technique().formula;
        let formula_parameters = fetch_plan.selected_technique().parameters.clone();

        // Step 5.85 — BACK-FILL: every lane's value for
        // every row it did not list. `bm25` from the plan-depth lexical read;
        // `vector` from the row's stored engram (one batched read) with the
        // Shape's binary metric; `dense` from the stored payloads (one batched
        // read per signal) folded as the lane folds its hits (forwarding
        // signals only, max over signals, `(cosine + 1) / 2`, 2 dp).
        let mut hamming_backfill: HashMap<String, f32> = HashMap::new();
        let mut dense_backfill: HashMap<String, f32> = HashMap::new();
        if let Some(probe) = f.query_probe.as_ref() {
            let jaccard = binary_metric_for(request.recall_shape.as_ref())
                == synapsekit::engine::metric::DenseMetric::JACCARD;
            for id in ordered_ids.iter().filter(|id| !vector_score_map.contains_key(*id)) {
                if let Some(stored) = f.engram_by_id.get(id) {
                    let similarity = if jaccard {
                        engram_lib::EngramLib::jaccard_similarities(probe, std::slice::from_ref(stored))[0] as f32
                    } else {
                        (256 - engram_lib::EngramLib::distance(probe, stored) as i64) as f32 / 256.0
                    };
                    hamming_backfill.insert(id.clone(), similarity);
                }
            }
        }
        if !f.dense_fill.is_empty() {
            let anti = request.recall_shape.as_ref().map(|s| s.anti_similar_lanes.clone()).unwrap_or_default();
            for (model_id, similarities) in &f.dense_fill {
                let key = format!("dense:{model_id}");
                // A forwarding signal raises the column; an excluded or
                // suppressed one, or an anti-similar lane, never does.
                if RecallShape::weight_or_default(&request.recall_shape, &key) <= 0.0 || anti.contains(&key) { continue; }
                for (id, similarity) in similarities {
                    let normalised = ((similarity + 1.0) / 2.0).clamp(0.0, 1.0);
                    f.dense_cosine_by_signal_by_id.entry(id.clone()).or_default().insert(model_id.clone(), normalised);
                    let entry = dense_backfill.entry(id.clone()).or_insert(0.0);
                    if normalised > *entry { *entry = normalised; }
                }
            }
            for value in dense_backfill.values_mut() { *value = (*value * 100.0).round() / 100.0; }
        }

        // Step 5.9 — the SPAN column: the encoder's best span cosine, while an
        // encoder is registered, the query has text and `signal:encoder` is
        // not 0. Every row when a reader needs the whole column (the plan's
        // span cell); otherwise the returned rows alone, after selection. A
        // failed read records `spanRerank` and leaves the column unscored.
        let mut span_hits: HashMap<String, crate::span_rerank::SpanRerankHit> = HashMap::new();
        let mut span_by_id: HashMap<String, f32> = HashMap::new();
        let span_stage_runs = span_source.is_some() && count > 0 && !query_str.is_empty()
            && RecallShape::weight_or_default(&request.recall_shape, RecallShape::SIGNAL_ENCODER) != 0.0;
        let span_pool_wide = span_stage_runs && fetch_plan.needs.fill.contains(&crate::recall_plan::RecallSignal::Span);
        let span_inputs = |ids: &[String], lexical: &HashMap<String, usize>| -> Vec<crate::span_rerank::SpanRerankInput> {
            ids.iter().map(|id| crate::span_rerank::SpanRerankInput {
                item_id: id.clone(), bm25_rank: lexical.get(id).copied().unwrap_or(usize::MAX / 2),
            }).collect()
        };
        if span_pool_wide {
            if let Some(message) = &f.span_failure {
                eprintln!("recall_scored: span column degraded (column stays unscored): {message}");
                degraded_stages.push("spanRerank".to_string());
            } else {
                let inputs = span_inputs(&ordered_ids, &f.lexical_rank_by_id);
                let query_vector = f.span_query_vector.clone().unwrap_or_default();
                for hit in crate::span_rerank::score(&inputs, &query_vector, &f.span_rows_by_id) {
                    span_by_id.insert(hit.item_id.clone(), hit.cosine);
                    span_hits.insert(hit.item_id.clone(), hit);
                }
            }
        }

        // Step 5.95 — the CROSS column: under a directive of `apply`, under the
        // signal log, or when the selected formula reads it. The pool is the
        // frame-admissible rows in the server's candidate pick order
        // (`cross_encoder_stage::pool_order`: raw score, or best lane rank
        // under `Legacy`), cut at the limits' pool (the caller's, else the
        // manifest `cross_encoder_pool` over the recall effort level's); the
        // pool rows' bodies are read late, at `Full`, for those rows alone (a
        // failed read leaves them empty).
        // The bodies this call read late (`Full`, by id), and how many reads.
        let mut body_by_id: HashMap<String, String> = HashMap::new();
        let mut body_reads: usize = 0;
        let mut cross_by_id: HashMap<String, f32> = HashMap::new();
        let mut cross_report: Option<CrossEncoderReport> = None;
        let mut cross_eligible: Option<HashSet<String>> = None;
        let cross_applied = request.rerank_directive.as_ref().is_some_and(|d| d.action == RerankAction::Apply);
        let cross_wanted = cross_applied || signal_log.is_some() || resolved_formula.reads_cross(&formula_parameters);
        let column_directive = request.rerank_directive.clone()
            .or_else(|| if cross_wanted { Some(RerankDirective::apply(Some("column"))) } else { None });
        if let Some(directive) = column_directive.as_ref() {
            if directive.action == RerankAction::Apply && count > 0 {
                let profile = Self::packaged_cross_encoder_profile(&directive.profile_id);
                let limits = profile.as_ref().map(|p| {
                    // Developer mode with a log configured: the WHOLE pool is
                    // scored (bounded by the ceiling) so every logged row
                    // carries its cross logit for the formula research.
                    #[cfg(feature = "developer")]
                    if signal_log.is_some() {
                        let whole = count.min(CrossEncoderLimits::POOL_CEILING);
                        return CrossEncoderLimits::new(whole, whole, p.spans);
                    }
                    // Without director limits (the column wanted by the formula
                    // or the log, no apply directive) the stage runs the effort
                    // level's own limits; low is the profile's.
                    if directive.is_strict_transcript() { CrossEncoderLimits::from_profile(&CrossEncoderProfile::minilm_l6()) }
                    // A column scored for a formula (no caller directive, so
                    // `cross_limits` is None) takes the manifest's pool and
                    // head over the recall effort level's, like a routed apply
                    // does, so a deepening pass can widen the formula's slice
                    // through `cross_encoder_pool` / `_head` without a
                    // directive.
                    else { cross_limits.unwrap_or_else(|| self.provisioned_cross_encoder_limits(handle, p, recall_settings.effective_effort())) }
                });
                // The rows the pool may take: frame-admissible, with every
                // lane's 1-based rank as the candidate buffer carries it
                // (locus, graph, hamming and dense their list positions; bm25
                // the plan-depth lexical rank, so a row another lane proposed
                // keeps where the keywords put it; span the span column's
                // order, higher first, ties by id) and the raw score: the max
                // of the per-lane finals the `final` column below is built
                // from, before normalisation.
                let span_rank: HashMap<&String, usize> = {
                    let mut scored: Vec<(&String, f32)> = span_by_id.iter().map(|(id, c)| (id, *c)).collect();
                    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.cmp(b.0)));
                    scored.into_iter().enumerate().map(|(i, (id, _))| (id, i + 1)).collect()
                };
                let pool_rows: Vec<crate::cross_encoder_stage::PoolRow> = ordered_ids.iter()
                    .filter(|id| drawer_index.contains_key(*id))
                    .map(|id| {
                        let mut lane_ranks: HashMap<String, usize> = HashMap::new();
                        for (lane, map) in [("locus", &locus_score_map), ("graph", &graph_score_map),
                                            ("hamming", &vector_score_map), ("dense", &dense_score_map)] {
                            if let Some(&(r, _)) = map.get(id) { lane_ranks.insert(lane.to_string(), r + 1); }
                        }
                        if let Some(&r) = f.lexical_rank_by_id.get(id) { lane_ranks.insert("bm25".to_string(), r); }
                        if let Some(&r) = span_rank.get(id) { lane_ranks.insert("span".to_string(), r); }
                        let locus = locus_score_map.get(id).map_or(0.0, |&(_, s)| s)
                            .max(graph_score_map.get(id).map_or(0.0, |&(_, s)| s));
                        let raw = locus
                            .max(bm25_score_map.get(id).map_or(0.0, |&(_, s)| s))
                            .max(vector_score_map.get(id).map_or(0.0, |&(_, s)| s))
                            .max(dense_score_map.get(id).map_or(0.0, |&(_, s)| s)
                                + f.dense_consensus_boost.get(id).copied().unwrap_or(0.0));
                        crate::cross_encoder_stage::PoolRow { id: id.clone(), lane_ranks, raw }
                    })
                    .collect();
                let ordered = crate::cross_encoder_stage::pool_order(&pool_rows, recall_settings.effective_pick());
                let pool_ids: Vec<String> = ordered.iter().take(limits.map_or(0, |l| l.pool)).cloned().collect();
                let _ = read_bodies(estate, &pool_ids, &mut body_by_id, &mut body_reads);
                let candidates: Vec<RecallHit> = pool_ids.iter().map(|id| RecallHit {
                    id: id.clone(),
                    drawer: drawer_index.get(id).map(|d| with_body(d, body_by_id.get(id).map(String::as_str).unwrap_or(""))),
                    sources: Vec::new(),
                    score: RecallScoreVector::ZERO, explanation: Vec::new(), span_hit: None,
                }).collect();
                // Whole-pool scoring for the developer signal log is a bulk lane
                // (`encoder.bulk_compute_unit`); the applied rerank is the recall lane.
                #[cfg(feature = "developer")]
                let cross_lane = if signal_log.is_some() {
                    crate::encoder_compute_units::EncoderLane::Bulk
                } else {
                    crate::encoder_compute_units::EncoderLane::Recall
                };
                #[cfg(not(feature = "developer"))]
                let cross_lane = crate::encoder_compute_units::EncoderLane::Recall;
                let (logits, eligible, report, degraded) =
                    self.score_cross_column(handle, routed_request, directive, profile.as_ref(), limits, candidates, now, cross_lane);
                cross_by_id = logits;
                cross_eligible = eligible;
                if degraded { degraded_stages.push(crate::cross_encoder_stage::DEGRADED_STAGE.to_string()); }
                cross_report = Some(report);
            } else if directive.action != RerankAction::Apply {
                cross_report = Some(CrossEncoderReport::bypassed(directive));
            }
        }
        let formula = if cross_applied
            && cross_report.as_ref().is_some_and(|r| r.status == crate::cross_encoder_stage::CrossEncoderStatus::Applied)
        {
            crate::recall_ranker::RecallFormula::CrossRerank
        } else {
            resolved_formula
        };

        let shape_signal_weight = |key: &str| -> f32 { RecallShape::weight_or_default(&request.recall_shape, key) };
        let id_refs: Vec<&str> = ordered_ids.iter().map(String::as_str).collect();
        // Ratings and the isPinned flag (feature-flag bit 16): the `Weighted`
        // formula's inputs on this scoring path, and under the log every row's,
        // so the log's `Weighted` score is the live one.
        let ratings_and_pins = |with: bool| -> (Vec<bool>, Vec<f32>) {
            if !with { return (Vec::new(), Vec::new()); }
            (ordered_ids.iter().map(|id| drawer_index.get(id).is_some_and(|d| d.has_feature_flag(
                locus_kit::drawer_operational::DrawerFeatureFlags::IS_PINNED))).collect(),
             ordered_ids.iter().map(|id| f.rating_by_id.get(id).copied().unwrap_or(0.0)).collect())
        };
        // Frame-admissible rows enter the MMR; after a failed pool load every
        // row does, its admissibility being unknown.
        let admissible: Vec<bool> = id_refs.iter().map(|id| {
            (drawer_index.contains_key(*id) || !f.pool_load_succeeded)
                && cross_eligible.as_ref().map_or(true, |e| e.contains(*id))
        }).collect();
        let subjects: Vec<&str> = id_refs.iter().map(|id| {
            drawer_index.get(*id).and_then(|d| d.subject.as_deref()).unwrap_or("")
        }).collect();
        let containers = Self::union_best_mmr_containers(&id_refs, drawer_index, chest_diversity);
        // Step 9.5 — the MMR's body view. Under a `Full` frame the admissible
        // pool's bodies, read late at `Full` (the shingle similarity reads
        // them); every other level runs the MMR on the source-mask Jaccard
        // proxy. A failed read degrades to the proxy (`pool.hydrateBodies.mmr`).
        // Frame-excluded rows never enter the view (RD-01 §F1).
        let mut mmr_view: HashMap<String, String> = HashMap::new();
        if request.frame.hydration_level == HydrationLevel::Full {
            let mut pool_ids: Vec<String> = drawer_index.keys().cloned().collect();
            pool_ids.sort();
            match read_bodies(estate, &pool_ids, &mut body_by_id, &mut body_reads) {
                Ok(()) => {
                    for id in &pool_ids {
                        if let Some(body) = body_by_id.get(id) { mmr_view.insert(id.clone(), body.clone()); }
                    }
                }
                Err(e) => {
                    eprintln!("[GeniusLocusKit] recall_union_best: pool.hydrateBodies.mmr degraded: {e:?}");
                    glk_emit!(
                        crate::telemetry::metric_names::POOL_HYDRATE_BODIES_MMR_DEGRADED, 1.0,
                        [("estate_id".to_string(), estate_tag.clone())].into_iter().collect::<HashMap<_, _>>()
                    );
                    degraded_stages.push("pool.hydrateBodies.mmr".to_string());
                }
            }
        }
        let primary_source_count = [locus_contributed, graph_contributed, bm25_contributed, vector_contributed, dense_contributed]
            .iter().filter(|c| **c).count().max(1);
        let has_bitmap_predicates = !request.frame.filter_chain.is_empty();
        let has_query_text = !query_str.is_empty();

        #[allow(clippy::type_complexity)]
        let fused_scored: Vec<(String, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>;
        let union_profile: Option<RecallUnionProfile>;
        // `budget.agreement × agreementBonus` from the `MatrixAware` pipeline,
        // for the explainer's `agreement=` token; 0 on every other path.
        let mut explain_agreement_scale: f32 = 0.0;
        if request.scoring == GLKRecallScoring::MatrixAware {
            // Lane columns: the lane's value where it listed the row, the
            // back-fill elsewhere; the graph lane's 0.5 rides the locus column.
            let mut col_locus: Vec<f32> = ordered_ids.iter().map(|id| {
                locus_score_map.get(id).map_or(0.0, |&(_, s)| s).max(graph_score_map.get(id).map_or(0.0, |&(_, s)| s))
            }).collect();
            let mut col_bm25: Vec<f32> = ordered_ids.iter().map(|id| {
                bm25_score_map.get(id).map_or_else(|| f.lexical_score_by_id.get(id).copied().unwrap_or(0.0), |&(_, s)| s)
            }).collect();
            let mut col_vector: Vec<f32> = ordered_ids.iter().map(|id| {
                vector_score_map.get(id).map_or_else(|| hamming_backfill.get(id).copied().unwrap_or(0.0), |&(_, s)| s)
            }).collect();
            let mut col_dense: Vec<f32> = ordered_ids.iter().map(|id| {
                dense_score_map.get(id).map_or_else(|| dense_backfill.get(id).copied().unwrap_or(0.0), |&(_, s)| s)
            }).collect();
            let source_masks = Self::union_best_source_masks(
                &ordered_ids, &locus_score_map, &graph_score_map, &bm25_score_map, &vector_score_map, &dense_score_map);
            let mut col_field_fit = vec![0.0_f32; count];
            let mut col_co_occur = vec![0.0_f32; count];
            let mut col_temporal = vec![0.0_f32; count];
            let mut col_graph = vec![0.0_f32; count];
            let mut col_preference = vec![0.0_f32; count];
            // Step 5.6 — matrix columns against the browse list's first row:
            // a query signature only under bitmap predicates and without a
            // question (the list is empty under one).
            if let (Some(tier), true) = (&matrix_tier, has_bitmap_predicates) {
                let query_coords: Vec<crate::matrix::MatrixValueCoord> = f.locus_list.first()
                    .and_then(|(id, _)| drawer_index.get(id.as_str()))
                    .map(Self::matrix_coords_for_drawer).unwrap_or_default();
                if !query_coords.is_empty() && tier.live_row_count > 0 {
                    let use_decayed = request.recall_shape.as_ref().is_some_and(|s| s.matrix_weighting == "decayed");
                    for (i, id) in ordered_ids.iter().enumerate() {
                        let candidate_coords: Vec<crate::matrix::MatrixValueCoord> =
                            drawer_index.get(id.as_str()).map(Self::matrix_coords_for_drawer).unwrap_or_default();
                        if candidate_coords.is_empty() { continue; }
                        col_field_fit[i] = tier.field_fit(&query_coords, &candidate_coords);
                        (col_co_occur[i], col_temporal[i]) =
                            Self::matrix_co_occurrence_and_temporal(tier, &query_coords, &candidate_coords, use_decayed);
                    }
                }
            }
            // Step 5.7 — graph and preference columns from the caches.
            if let Some(cache) = &graph_cache {
                for (i, id) in ordered_ids.iter().enumerate() { col_graph[i] = cache.graph_score(id); }
            }
            if let Some(store) = &preference_store {
                for (i, id) in ordered_ids.iter().enumerate() { col_preference[i] = store.preference_score(id); }
            }
            // Step 5.8 — sub-span dense refinement (off unless the request
            // turns it on): max-cosine blend under this coordinator's
            // `sub_span_budget()` (the CorpusKit default unless a test lowered
            // the window count), candidates in priority order (bm25, then
            // Hamming similarity descending, then id ascending).
            if request.sub_span_scoring == GLKSubSpanScoring::On && has_query_text {
                if let Some(c) = corpus {
                    let mut priority: Vec<usize> = (0..count).collect();
                    priority.sort_by(|&a, &b| {
                        col_bm25[b].partial_cmp(&col_bm25[a]).unwrap_or(std::cmp::Ordering::Equal)
                            .then(col_vector[b].partial_cmp(&col_vector[a]).unwrap_or(std::cmp::Ordering::Equal))
                            .then(ordered_ids[a].cmp(&ordered_ids[b]))
                    });
                    let candidate_ids: Vec<&str> = priority.iter().map(|&i| ordered_ids[i].as_str()).collect();
                    let outcome = c.score_sub_spans(&query_str, &candidate_ids, self.sub_span_budget());
                    for (i, id) in ordered_ids.iter().enumerate() {
                        if let Some(&sub_span) = outcome.scores.get(id) { col_dense[i] = col_dense[i].max(sub_span); }
                    }
                    if outcome.truncated {
                        degraded_stages.push("subSpan.budget".to_string());
                        sub_span_unscored.extend(outcome.unscored_ids);
                    }
                }
            }
            // The `final` column the profile reads: the max of the per-lane
            // finals (the locus/graph ramp, the lane's bm25 and Hamming scores,
            // the dense cosine plus its consensus boost); the back-fill and
            // step 5.8 never raise it.
            let mut col_final: Vec<f32> = ordered_ids.iter().enumerate().map(|(i, id)| {
                let bm25 = bm25_score_map.get(id).map_or(0.0, |&(_, s)| s);
                let vector = vector_score_map.get(id).map_or(0.0, |&(_, s)| s);
                let dense = dense_score_map.get(id).map_or(0.0, |&(_, s)| s)
                    + f.dense_consensus_boost.get(id).copied().unwrap_or(0.0);
                col_locus[i].max(bm25).max(vector).max(dense)
            }).collect();
            #[cfg(feature = "developer")]
            let magnitudes: HashMap<String, Vec<f32>> = [
                ("locus", &col_locus), ("bm25", &col_bm25), ("vector", &col_vector), ("dense", &col_dense),
                ("fieldFit", &col_field_fit), ("coOccurrence", &col_co_occur), ("temporal", &col_temporal),
                ("graph", &col_graph), ("preference", &col_preference), ("final", &col_final),
            ].into_iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
            for col in [&mut col_locus, &mut col_bm25, &mut col_vector, &mut col_dense, &mut col_field_fit,
                        &mut col_co_occur, &mut col_temporal, &mut col_graph, &mut col_preference, &mut col_final] {
                Self::normalize_column(col, count);
            }
            let profile = RecallUnionProfile::compute(
                &col_locus, &col_bm25, &col_vector, &col_co_occur, &source_masks, &col_final, count, primary_source_count);
            union_profile = Some(profile);
            let weights = RecallWeights::adaptive(has_bitmap_predicates, has_query_text, &profile);
            let absent = Self::absent_signal_columns(
                matrix_tier.is_some(), has_query_text,
                ordered_ids.iter().any(|id| span_by_id.contains_key(id)),
                ordered_ids.iter().any(|id| cross_by_id.contains_key(id)),
                &col_field_fit, &col_co_occur, &col_temporal, &col_graph, &col_preference, count);
            let budget = crate::recall_signal_budget::RecallSignalBudget::resolve(&weights, shape_signal_weight, &absent);
            explain_agreement_scale = budget.agreement * crate::recall_ranker::AGREEMENT_BONUS;
            let mut rows = crate::recall_ranker::RecallRows::new(ordered_ids.clone());
            #[cfg(feature = "developer")]
            { rows.magnitudes = magnitudes; }
            rows.source_mask = source_masks.clone();
            rows.locus = col_locus.clone();
            rows.bm25 = col_bm25.clone();
            rows.vector = col_vector.clone();
            rows.dense = col_dense.clone();
            rows.field_fit = col_field_fit.clone();
            rows.co_occurrence = col_co_occur.clone();
            rows.temporal = col_temporal.clone();
            rows.graph = col_graph.clone();
            rows.preference = col_preference.clone();
            rows.final_score = col_final.clone();
            Self::record_supply_lane_ranks(
                &mut rows, &locus_score_map, &graph_score_map, &bm25_score_map, &vector_score_map, &dense_score_map);
            Self::attach_encoder_columns(&mut rows, &span_by_id, &cross_by_id, &f.lexical_rank_by_id);
            // This path's `Weighted` inputs are every row's.
            let (pinned, rating) = ratings_and_pins(true);
            let rank_context = crate::recall_ranker::RankContext {
                formula, parameters: formula_parameters.clone(), scoring: request.scoring,
                query: request.query_text.clone().unwrap_or_default(), budget: Some(budget.clone()),
                lane_weight: &shape_signal_weight, dense_discrimination_factor: f.dense_discrimination_factor,
                pinned, rating,
                rrf_lanes: crate::recall_ranker::LANE_RANK_KEYS.iter().map(|l| l.to_string()).collect(),
                log_path: signal_log.as_ref().map(|t| t.0.clone()),
                log_run_id: signal_log.as_ref().and_then(|t| t.1.clone()),
                dense_signals: &f.dense_cosine_by_signal_by_id,
            };
            let lambda = Self::union_best_mmr_lambda(weights.diversity);
            let (content_key, shingles, mmr_budget_truncated) =
                Self::union_best_mmr_bodies(&id_refs, &mmr_view);
            if mmr_budget_truncated { degraded_stages.push("unionBest.mmrBudget".to_string()); }
            // ρ = budget.redistribution keeps the similarity term on the
            // redistributed relevance scale (COL-2).
            let (scores, ranked) = crate::recall_ranker::rank(&rows, &rank_context, &fetch_plan.techniques, |scores| {
                Self::union_best_mmr_select(
                    scores, &source_masks, &admissible, &content_key, &shingles,
                    &subjects, &containers, lambda, budget.redistribution, request.limit, &mut degraded_stages)
            });
            fused_scored = ranked.iter().map(|r| {
                let i = r.index;
                (ordered_ids[i].clone(), scores[i], col_locus[i], col_bm25[i], col_vector[i], col_dense[i],
                 col_field_fit[i], col_co_occur[i], col_temporal[i], col_graph[i], col_preference[i])
            }).collect();
        } else {
            // `Rrf` has no distinct fusion on this lane: the selected formula
            // scores, and the fallback is recorded.
            if request.scoring == GLKRecallScoring::Rrf {
                degraded_stages.push("unionBest.rrf".to_string());
                glk_emit!(
                    crate::telemetry::metric_names::UNION_BEST_RRF_FALLBACK, 1.0,
                    [("estate_id".to_string(), estate_tag.clone())].into_iter().collect::<HashMap<_, _>>()
                );
            }
            // The rows: each column the lane's value
            // (or the back-fill), the graph lane's 0.5 on the locus column, and
            // `final` the max of the per-lane finals, the dense cosine with its
            // consensus boost.
            let mut col_locus: Vec<f32> = Vec::with_capacity(count);
            let mut col_bm25: Vec<f32> = Vec::with_capacity(count);
            let mut col_vector: Vec<f32> = Vec::with_capacity(count);
            let mut col_dense: Vec<f32> = Vec::with_capacity(count);
            let mut col_final: Vec<f32> = Vec::with_capacity(count);
            for id in &ordered_ids {
                let locus = locus_score_map.get(id).map_or(0.0, |&(_, s)| s).max(graph_score_map.get(id).map_or(0.0, |&(_, s)| s));
                let bm25 = bm25_score_map.get(id).map_or_else(|| f.lexical_score_by_id.get(id).copied().unwrap_or(0.0), |&(_, s)| s);
                let vec = vector_score_map.get(id).map_or_else(|| hamming_backfill.get(id).copied().unwrap_or(0.0), |&(_, s)| s);
                let dense = dense_score_map.get(id).map_or_else(|| dense_backfill.get(id).copied().unwrap_or(0.0), |&(_, s)| s);
                let boost = f.dense_consensus_boost.get(id).copied().unwrap_or(0.0);
                col_locus.push(locus);
                col_bm25.push(bm25);
                col_vector.push(vec);
                col_dense.push(dense);
                col_final.push(locus.max(bm25).max(vec).max(dense + boost));
            }
            let source_masks = Self::union_best_source_masks(
                &ordered_ids, &locus_score_map, &graph_score_map, &bm25_score_map, &vector_score_map, &dense_score_map);
            for col in [&mut col_locus, &mut col_bm25, &mut col_vector, &mut col_dense, &mut col_final] {
                Self::normalize_column(col, count);
            }
            // No matrix pass on this scoring: the co-occurrence column the
            // profile reads is zero. The profile and the adaptive weights give
            // λ; the returned profile is ZERO on this path.
            let col_co_occur = vec![0.0_f32; count];
            let profile = RecallUnionProfile::compute(
                &col_locus, &col_bm25, &col_vector, &col_co_occur, &source_masks, &col_final, count, primary_source_count);
            let weights = RecallWeights::adaptive(has_bitmap_predicates, has_query_text, &profile);
            let lambda = Self::union_best_mmr_lambda(weights.diversity);
            let mut rows = crate::recall_ranker::RecallRows::new(ordered_ids.clone());
            rows.source_mask = source_masks.clone();
            rows.locus = col_locus.clone();
            rows.bm25 = col_bm25.clone();
            rows.vector = col_vector.clone();
            rows.dense = col_dense.clone();
            rows.final_score = col_final.clone();
            Self::record_supply_lane_ranks(
                &mut rows, &locus_score_map, &graph_score_map, &bm25_score_map, &vector_score_map, &dense_score_map);
            Self::attach_encoder_columns(&mut rows, &span_by_id, &cross_by_id, &f.lexical_rank_by_id);
            // No formula on this scoring reads ratings but `Weighted`, which the
            // log scores for every row: it gets them when the log is on.
            let (pinned, rating) = ratings_and_pins(signal_log.is_some());
            let rank_context = crate::recall_ranker::RankContext {
                formula, parameters: formula_parameters.clone(), scoring: request.scoring,
                query: request.query_text.clone().unwrap_or_default(), budget: None,
                lane_weight: &shape_signal_weight, dense_discrimination_factor: f.dense_discrimination_factor,
                pinned, rating,
                rrf_lanes: crate::recall_ranker::LANE_RANK_KEYS.iter().map(|l| l.to_string()).collect(),
                log_path: signal_log.as_ref().map(|t| t.0.clone()),
                log_run_id: signal_log.as_ref().and_then(|t| t.1.clone()),
                dense_signals: &f.dense_cosine_by_signal_by_id,
            };
            let (content_key, shingles, mmr_budget_truncated) =
                Self::union_best_mmr_bodies(&id_refs, &mmr_view);
            if mmr_budget_truncated { degraded_stages.push("unionBest.mmrBudget".to_string()); }
            // No budget touches the normalised `final`: the similarity term
            // runs at scale 1.0.
            let (scores, ranked) = crate::recall_ranker::rank(&rows, &rank_context, &fetch_plan.techniques, |scores| {
                Self::union_best_mmr_select(
                    scores, &source_masks, &admissible, &content_key, &shingles,
                    &subjects, &containers, lambda, 1.0, request.limit, &mut degraded_stages)
            });
            fused_scored = ranked.iter().map(|r| {
                let i = r.index;
                (ordered_ids[i].clone(), scores[i], col_locus[i], col_bm25[i], col_vector[i], col_dense[i],
                 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32)
            }).collect();
            union_profile = Some(RecallUnionProfile::ZERO);
        }

        // The span column for the returned rows when no reader needed it for
        // every row: the returned hits carry their best span either way.
        if span_stage_runs && !span_pool_wide && !fused_scored.is_empty() {
            let selected_ids: Vec<String> = fused_scored.iter().map(|t| t.0.clone()).collect();
            crate::recall_fetch::fetch_span_rows(&selected_ids, &request, span_source.as_ref(), &mut f);
            if let Some(message) = &f.span_failure {
                eprintln!("recall_scored: span column degraded (column stays unscored): {message}");
                degraded_stages.push("spanRerank".to_string());
            } else {
                let inputs = span_inputs(&selected_ids, &f.lexical_rank_by_id);
                let query_vector = f.span_query_vector.clone().unwrap_or_default();
                for hit in crate::span_rerank::score(&inputs, &query_vector, &f.span_rows_by_id) {
                    span_by_id.insert(hit.item_id.clone(), hit.cosine);
                    span_hits.insert(hit.item_id.clone(), hit);
                }
            }
        }

        // Step 10.5 — the returned rows' bodies: the MMR view under `Full`,
        // one late `Full` read of the selected rows under `Structured`, none
        // under `BitmapOnly`. A failed read leaves the hits' content empty
        // (`pool.hydrateBodies.return`).
        let drawer_index = &f.drawer_index;
        let pool_load_succeeded = f.pool_load_succeeded;
        let returned_bodies: HashMap<String, String> = match request.frame.hydration_level {
            HydrationLevel::Full => mmr_view,
            HydrationLevel::Structured => {
                let selected: Vec<String> = fused_scored.iter()
                    .map(|t| t.0.clone()).filter(|id| drawer_index.contains_key(id)).collect();
                match read_bodies(estate, &selected, &mut body_by_id, &mut body_reads) {
                    Ok(()) => selected.iter()
                        .filter_map(|id| body_by_id.get(id).map(|b| (id.clone(), b.clone()))).collect(),
                    Err(e) => {
                        eprintln!("[GeniusLocusKit] recall_union_best: pool.hydrateBodies.return degraded: {e:?}");
                        glk_emit!(
                            crate::telemetry::metric_names::POOL_HYDRATE_BODIES_RETURN_DEGRADED, 1.0,
                            [("estate_id".to_string(), estate_tag.clone())].into_iter().collect::<HashMap<_, _>>()
                        );
                        degraded_stages.push("pool.hydrateBodies.return".to_string());
                        HashMap::new()
                    }
                }
            }
            HydrationLevel::BitmapOnly => HashMap::new(),
        };
        f.reads.body_reads += body_reads;

        // The hits: frame-admissible rows (`drawer_index` is the
        // frame-filtered pool) with the late body; after a failed pool load
        // the rows it was for are kept without a drawer (GLK B-16). Then the
        // supply lanes as sources, every column on the score vector, the
        // explainer's lines and the dense provenance.
        let hits: Vec<RecallHit> = fused_scored.into_iter()
            .filter(|(id, ..)| drawer_index.contains_key(id) || !pool_load_succeeded)
            .map(|(id, final_s, locus_s, bm25_s, vec_s, dense_s, ff_s, co_s, t_s, g_s, p_s)| {
                let drawer = drawer_index.get(&id)
                    .map(|d| with_body(d, returned_bodies.get(&id).map(String::as_str).unwrap_or("")));
                let mut sources = Vec::new();
                if locus_contributed && locus_score_map.contains_key(&id) { sources.push(RecallEvidencePath::LocusBitmap); }
                if graph_contributed && graph_score_map.contains_key(&id) { sources.push(RecallEvidencePath::LocusGraph); }
                if bm25_contributed && bm25_score_map.contains_key(&id) { sources.push(RecallEvidencePath::CorpusBm25); }
                if vector_contributed && vector_score_map.contains_key(&id) { sources.push(RecallEvidencePath::VectorHamming); }
                if dense_contributed && dense_score_map.contains_key(&id) { sources.push(RecallEvidencePath::VectorDense); }
                // popcount(source_mask) for the agreement token, read before the
                // empty-set fallback (a hit with no supply bit earned 0).
                let supply_bits = sources.len() as f32;
                if sources.is_empty() { sources.push(RecallEvidencePath::LocusBitmap); }
                let score = RecallScoreVector {
                    locus: locus_s, bm25: bm25_s, vector: vec_s, field_fit: ff_s, co_occurrence: co_s,
                    temporal: t_s, graph: g_s, preference: p_s, redundancy_penalty: 0.0, final_score: final_s,
                    dense: dense_s,
                    span: span_by_id.get(&id).copied().unwrap_or(f32::NAN),
                    cross: cross_by_id.get(&id).copied().unwrap_or(f32::NAN),
                };
                let span_hit = span_hits.get(&id).cloned();
                let bare = RecallHit { id, drawer, sources, score, explanation: Vec::new(), span_hit };
                let mut explanation = crate::recall_explainer::explain(
                    &bare, request.query_text.is_some(), &plan, request.scoring,
                    explain_agreement_scale * supply_bits / 5.0, sub_span_unscored.contains(&bare.id));
                if let Some(voters) = f.dense_signals_by_id.get(&bare.id) {
                    if !voters.is_empty() {
                        let names: Vec<String> = voters.iter().map(|m| format!("vectorDense:{m}")).collect();
                        explanation.push(format!("denseSignals: {}", names.join(", ")));
                    }
                }
                RecallHit { explanation, ..bare }
            })
            .collect();

        // Keep the record for a later call of the same key: never one a read
        // failed in, and only while no write landed since the fetch began.
        self.last_recall_read_counts.borrow_mut().insert(*handle, f.reads.clone());
        let withheld_by_sensitivity = if f.scan_ran { f.scan_withheld } else { f.pool_withheld };
        let query_lattice_anchor = f.query_lattice_anchor.clone();
        let dense_lane_status = f.dense_lane_status.clone();
        if storable && !f.transient_failure
            && self.recall_generations.borrow().get(handle).copied().unwrap_or(0) == generation
        {
            self.recall_fetch_caches.borrow_mut().entry(*handle).or_default().store(key, f, generation, now);
        }
        Ok(GLKRecallResult {
            request,
            plan,
            union_profile,
            dense_lane_status,
            degraded_stages,
            hits,
            withheld_by_sensitivity,
            lane_ranks,
            query_lattice_anchor,
            cross_encoder: cross_report,
            route: None,
        })
    }
}
