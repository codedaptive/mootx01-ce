//! `EstateCoordinator::recall_scored`: Route a `GLKRecallRequest` through the scored Recall
//! Director.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - recall_scored

    /// Route a `GLKRecallRequest` through the scored Recall Director.
    ///
    /// The plain nine-verb `recall(handle, frame, now)` method is a separate
    /// entry point; this method is an additive scored path on top of it.
    ///
    /// Scoring modes:
    ///
    /// **LocusOnly** — drains the LocusKit bitmap-index lane up to `frontier_k`
    /// rows, applies the limit, and wraps each drawer as a `RecallHit` with
    /// `score: RecallScoreVector::locus(1.0)` and `sources: [LocusBitmap]`.
    ///
    /// **Hybrid** — runs all three lanes: locus (bitmap), BM25 (`bm25_top_k_by_source`
    /// on the registered `Corpus`), and vector (`find_nearest` on the registered
    /// `VectorStore`). Fuses via RRF (k=60). The BM25 and vector lanes need a
    /// registered corpus, whatever vector store is: without one the locus lane
    /// is fused alone under its Shape weight, with no query lattice anchor.
    ///
    /// **CorpusOnly** — BM25 + vector lanes only (locus lane excluded). With no
    /// corpus registered: under `AllowDegraded` the LocusOnly recall under a
    /// LocusOnly plan, `corpusOnly.degraded` first in the degraded stages;
    /// under `FailClosed`, `RecallLaneUnavailable(Corpus)`.
    ///
    /// **UnionBest** — all three lanes + union profile. No fallback: each lane
    /// proposes when its inputs exist (`plan_union_best`): the graph lane
    /// always; BM25 and dense with a corpus and query text; Hamming with a
    /// corpus, a vector store and query text; the fingerprint lane with a
    /// vector store and query text; the locus lane unless a corpus and query
    /// text are both present. With no query text, or with neither a corpus nor
    /// a vector store, the locus and graph lanes run alone.
    ///
    /// **NodeTreeNative** — host-tree topology path. Drawer retrieval delegates to
    /// the LocusOnly bitmap lane; tree-edge union is performed in `recall_tunnels`.
    ///
    /// All modes return `VerbDispatchError::EstateNotOpen` on a stale handle.
    /// `now` is explicit per the Rust substrate's determinism convention.
    pub fn recall_scored(
        &self,
        handle: &EstateHandle,
        mut request: GLKRecallRequest,
        now: i64,
    ) -> Result<GLKRecallResult, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // Release a cross encoder that has sat idle past the idle time before
        // this recall (the engine reads no clock; `now` is the caller's).
        self.release_idle_cross_encoders(now);
        // Only the External-origin trace job below carries traces. Inner
        // Locus frames are candidate acquisition, even when callers supply a
        // legacy trace budget (for example temporal recall).
        request.frame.trace_limit = None;

        // Frontier-K bounds candidate retrieval: min(max(limit * 4, 64), 256).
        // Enough candidates for inter-lane deduplication without unbounded
        // row retrieval.
        //
        // Three-level precedence (highest to lowest):
        //   1. request.frontier_k — per-call override, clamped to [64, 256].
        //   2. recall_shape.frontier_k — shape-level override,
        //      also clamped via effective_frontier_k.
        //   3. Engine formula — computed_frontier_k, the default above.
        //
        // No override can exceed [64, 256], so no caller can request an
        // unbounded scan.
        let frontier_k = Self::frontier_k_for(&request);

        let plan = RecallPlan {
            effective_mode: request.mode,
            frontier_k,
            weights: RecallWeights::UNIFORM,
        };
        // Extract test seam values before the multi-lane dispatch.
        // Each seam is single-use (consumed here, cleared in the RefCell) so the
        // next call after injection fires the seam exactly once, then resumes
        // normal behaviour.
        //
        // cfg(any(test, feature = "test-seams")): active for unit tests inside
        // the crate (cfg(test)) AND for integration tests in tests/ which enable
        // the "test-seams" feature. Production builds carry neither — zero overhead.
        #[cfg(any(test, feature = "test-seams"))]
        let forced_vector_hamming_error = self.test_force_vector_hamming_error.borrow_mut().take();
        #[cfg(not(any(test, feature = "test-seams")))]
        let forced_vector_hamming_error: Option<String> = None;

        #[cfg(any(test, feature = "test-seams"))]
        let forced_embed_error = self.test_force_embed_error.borrow_mut().take();
        #[cfg(not(any(test, feature = "test-seams")))]
        let forced_embed_error: Option<String> = None;

        #[cfg(any(test, feature = "test-seams"))]
        let forced_pool_error = self.test_force_pool_get_drawers_error.borrow_mut().take();
        #[cfg(not(any(test, feature = "test-seams")))]
        let forced_pool_error: Option<String> = None;

        // Recall router: consult the route list before reading the directive.
        // The coordinator resolves each route's estate preference here (the
        // router itself never touches the estate), then the router walks
        // `RECALL_ROUTES` against the question's content shape and returns
        // either the original request or a transformed one (with a directive
        // applied). A request that already carries a directive is never
        // re-routed. The estate read is a RAM-resident dictionary hit, not
        // disk I/O.
        let route_preferences = self.provisioned_recall_route_preferences(handle);
        let (routed_request, fired_route_key) = crate::recall_router::apply_recall_routes(
            request.clone(), &route_preferences);

        // Cross-encoder stage (`cross_encoder_stage`): resolve the directive
        // before the lanes run so the lanes' presentation cut can be widened
        // to the stage's pool. The plan (frontier_k) above is computed from
        // the caller's limit and is unchanged, so the candidate pool the lanes
        // score is identical with or without a directive; only the cut is
        // wider, and the caller's limit is re-applied after the stage. A None
        // or bypass directive leaves `lane_request` equal to `routed_request`.
        let directive = routed_request.rerank_directive.clone();
        // The server's recall effort and candidate pick, read once so one
        // recall runs under one value (`recall_settings.rs`).
        let recall_settings = self.recall_settings;
        let mut cross_encoder_limits: Option<CrossEncoderLimits> = None;
        // Whether the limits came from the recall effort setting: the report
        // then records the level and the pick.
        let mut limits_from_setting = false;
        let mut lane_request = routed_request.clone();
        if let Some(d) = directive.as_ref().filter(|d| d.action == RerankAction::Apply) {
            if let Some(profile) = Self::packaged_cross_encoder_profile(&d.profile_id) {
                // Strict transcript keeps the frozen product recipe.
                let limits = if d.is_strict_transcript() {
                    CrossEncoderLimits::from_profile(&CrossEncoderProfile::minilm_l6())
                } else {
                    limits_from_setting = true;
                    self.provisioned_cross_encoder_limits(handle, &profile, recall_settings.effective_effort())
                };
                if routed_request.limit < limits.pool {
                    lane_request.limit = limits.pool;
                }
                cross_encoder_limits = Some(limits);
            }
        }

        let result = match request.mode {
            GLKRecallMode::LocusOnly => {
                Self::recall_scored_locus_only(
                    estate, lane_request.clone(), plan, now, self.live_content_filter(handle),
                )
            }
            GLKRecallMode::UnionBest => self.recall_union_best(
                estate, lane_request.clone(), plan, now, handle,
                forced_vector_hamming_error, forced_embed_error, forced_pool_error,
                // The request's door names the log file (door-prefixed for
                // every door but memory_search, recall_signal_log.rs).
                self.developer_log_target_for_door(handle, lane_request.door.as_deref()),
                cross_encoder_limits, recall_settings, &routed_request,
            ),
            // CorpusOnly with no corpus reads no lane of its own: refused under
            // FailClosed, the LocusOnly recall under AllowDegraded. Its result
            // goes through the same admission gate, directive report, route and
            // trace job below as every other arm's.
            GLKRecallMode::CorpusOnly if !self.corpus_kits.contains_key(handle) => {
                Self::recall_scored_corpus_only_without_corpus(
                    estate, lane_request.clone(), plan, now, self.live_content_filter(handle),
                )
            }
            GLKRecallMode::Hybrid | GLKRecallMode::CorpusOnly => {
                let corpus = self.corpus_kits.get(handle).cloned();
                let vector = self.vector_stores.get(handle).cloned();
                Self::recall_scored_multi_lane(
                    estate, lane_request.clone(), plan, now, corpus, vector,
                    self.live_content_filter(handle), handle,
                    forced_vector_hamming_error, forced_embed_error, forced_pool_error,
                    // The request's door names the log file (door-prefixed
                    // for every door but memory_search, recall_signal_log.rs).
                    self.developer_log_target_for_door(handle, lane_request.door.as_deref()),
                )
            }
            GLKRecallMode::NodeTreeNative => {
                // NodeTreeNative injects host-tree topology edges into the
                // StructureGraph via recall_tunnels (the structural lens path),
                // not via the scored drawer-recall path. For drawer retrieval,
                // delegate to the locusOnly bitmap lane so all estate drawers
                // are reachable through the normal bitmap filter.
                Self::recall_scored_locus_only(
                    estate, lane_request.clone(), plan, now, self.live_content_filter(handle),
                )
            }
        }?;

        // §11.18 anomalous-flag admission gate — applied BEFORE the trace and
        // dreaming enqueues so trace rows and the dreaming pipeline only see the
        // candidates the caller actually receives.
        //
        // None  = no filtering (byte-identical to a request without this param).
        // Some(true)  = admit ONLY anomalous drawers (bit 26 set).
        // Some(false) = EXCLUDE anomalous drawers (bit 26 clear).
        //
        // Hits without a hydrated drawer (drawer == None) are always admitted —
        // the is_anomalous bit requires a hydrated body to test. lane_ranks is
        // preserved verbatim so trace-row attribution is correct for surviving ids.
        let result = if let Some(anomalous_filter) = request.anomalous_filter {
            let admissible: Vec<RecallHit> = result.hits.into_iter().filter(|hit| {
                match &hit.drawer {
                    None => true,  // unhydrated — admit unchanged
                    Some(drawer) => drawer.is_anomalous() == anomalous_filter,
                }
            }).collect();
            GLKRecallResult {
                request: result.request,
                plan: result.plan,
                union_profile: result.union_profile,
                hits: admissible,
                withheld_by_sensitivity: result.withheld_by_sensitivity,
                dense_lane_status: result.dense_lane_status,
                degraded_stages: result.degraded_stages,
                lane_ranks: result.lane_ranks,
                // Passthrough: carry the pre-computed anchor unchanged.
                // Single-derivation doctrine — the director derives once;
                // the anomalous filter is a pure-hit-set operation, not a recall.
                query_lattice_anchor: result.query_lattice_anchor,
                cross_encoder: result.cross_encoder,
                route: None,
            }
        } else {
            result
        };

        // The cross column was scored inside the UnionBest lane (step 5.95)
        // and, under a directive of `apply`, ranked by the Ranker's
        // `CrossRerank` formula there; the lane's result carries the report
        // and any degraded stage. Nothing reorders after the admission gate.
        // The caller's limit is re-applied ONLY when the lanes were widened to
        // the pool. A directive on a lane other than UnionBest (the hybrid and
        // corpus-only lanes score no cross column) is reported degraded with
        // `lane_unsupported`, and the incoming order stands.
        let result = if let Some(directive) = directive.as_ref() {
            let mut hits = result.hits;
            if lane_request.limit != routed_request.limit {
                hits.truncate(routed_request.limit);
            }
            let mut degraded_stages = result.degraded_stages;
            let mut report = match result.cross_encoder {
                Some(report) => report,
                None if directive.action == RerankAction::Apply => {
                    degraded_stages.push(crate::cross_encoder_stage::DEGRADED_STAGE.to_string());
                    CrossEncoderReport::degraded(
                        directive, crate::cross_encoder_stage::reason::LANE_UNSUPPORTED, cross_encoder_limits)
                }
                None => CrossEncoderReport::bypassed(directive),
            };
            if limits_from_setting && report.status != crate::cross_encoder_stage::CrossEncoderStatus::Bypassed {
                report = report.with_setting(recall_settings.effective_effort(), recall_settings.effective_pick());
            }
            // Store the original caller `request` — `result.request` is what
            // the caller asked for. The route and cross_encoder fields
            // communicate what the director did on top of it.
            GLKRecallResult {
                request: request.clone(),
                plan: result.plan,
                union_profile: result.union_profile,
                hits,
                withheld_by_sensitivity: result.withheld_by_sensitivity,
                dense_lane_status: result.dense_lane_status,
                degraded_stages,
                lane_ranks: result.lane_ranks,
                query_lattice_anchor: result.query_lattice_anchor,
                cross_encoder: Some(report),
                route: None,
            }
        } else {
            result
        };

        // Queue reward-cycle traces and dreaming work only for external-origin
        // scored recalls on non-frozen handles.
        //
        // Guard (spec §12.2 + B-10a):
        //   - frozen handles skip both enqueues and keep the recall result unchanged.
        //   - origin must be External — only ARIA boundary recalls are dreaming
        //     candidates; internal reads (dreaming daemon, standing signals, recipes,
        //     migration, benchmarks) must NEVER enqueue (they would feed back into
        //     the dreaming pipeline, creating a self-referential loop).
        //   - the dreaming item needs ≥ 2 distinct surfaced drawer ids — a single
        //     drawer makes no co-recall pair for the REM-ALPHA drainer. The guard
        //     is enforced inside `enqueue_dreaming_item`. The trace job has no
        //     such guard: one surfaced hit queues its trace.
        //
        // Both enqueues stamp the per-estate queue's HLC with `now` (epoch
        // milliseconds, the unit `recall_scored` takes). No SystemTime::now()
        // inside this engine — determinism rule.
        let mut result = result;
        // Inject the fired route key so callers can see which route, if any,
        // transformed this request. None when no route fired (the common case).
        result.route = fired_route_key;
        if request.origin == RecallOrigin::External && !self.is_frozen_handle(handle) {
            // Reward-cycle traces. Built here, not in the inner locus frame, so
            // the traced rows are the hits the caller ACTUALLY receives, with
            // door/composition/lane_ranks attribution. trace_limit caps the
            // rows to what the caller receives when a pool-fetching caller
            // passes a coarse pool as `limit` (B-10a budget contract). The rows
            // go on the per-estate queue's `recall-trace` stream before the
            // reply, so the reply never waits on the estate's transaction gate
            // (GENIUSLOCUSKIT_SPEC "Reward traces leave the reply path"); the
            // background writer and the readers' drain insert them.
            // FAIL-CLOSED: a failed enqueue never fails the recall; it is
            // surfaced on degraded_stages as "recall.trace_write_failed".
            let budget = request.trace_limit.unwrap_or(request.limit);
            let count = budget.min(result.hits.len());
            // Millisecond form: every recall-window bound is compared in this
            // form (LOCUSKIT_SPEC I-7).
            let recalled_at = persistence_kit::timestamp::format_iso8601(now);
            let composition = request.composition.clone().unwrap_or_else(|| {
                format!("{}/{}", request.mode.raw_value(), request.scoring.raw_value())
            });
            let traces: Vec<RecallTraceItem> = result
                .hits[..count]
                .iter()
                .map(|hit| {
                    let packed = result.lane_ranks.get(&hit.id).and_then(RecallTraceItem::pack_lane_ranks);
                    RecallTraceItem::new(
                        uuid::Uuid::new_v4().to_string(),
                        hit.id.clone(),
                        recalled_at.clone(),
                        Some(hit.score.final_score as f64),
                        0,
                    )
                    .with_attribution(request.door.clone(), Some(composition.clone()), packed)
                })
                .collect();
            if self.enqueue_recall_trace_job(handle, &traces, now) == QueuedJobOutcome::Failed {
                result.degraded_stages.push("recall.trace_write_failed".to_string());
            }

            let drawers: Vec<Drawer> = result.hits.iter()
                .filter_map(|h| h.drawer.clone())
                .collect();
            // A failed dreaming enqueue stays logged inside; it changes no reply.
            self.enqueue_dreaming_item(handle, &drawers, now);
        }

        Ok(result)
    }
}
