//! `EstateCoordinator::score_cross_column`: Score the `cross` column: the pair classifier's best
//! logit for each of the first `limits.head` candidates of the pool (the first `limits.pool` of
//! `candidates`, in the order the director proposes them).
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Score the `cross` column: the pair classifier's best logit for each of
    /// the first `limits.head` candidates of the pool (the first `limits.pool`
    /// of `candidates`, in the order the director proposes them). The column
    /// is atomic (ruling): nothing here reorders or fuses; the
    /// Ranker's `CrossRerank` formula ranks by it when the directive applies,
    /// and every logit is logged. The returned eligible set (strict only)
    /// names the rows the strict transcript recipe admits; the director
    /// returns no other row under a strict directive. Never fails: every
    /// failure is a degrade with no logits and its reason on the report.
    pub(super) fn score_cross_column(
        &self,
        handle: &EstateHandle,
        request: &GLKRecallRequest,
        directive: &RerankDirective,
        profile: Option<&CrossEncoderProfile>,
        limits: Option<CrossEncoderLimits>,
        candidates: Vec<RecallHit>,
        now_millis: i64,
        lane: crate::encoder_compute_units::EncoderLane,
    ) -> (HashMap<String, f32>, Option<HashSet<String>>, CrossEncoderReport, bool) {
        use crate::cross_encoder_stage::{self as stage, reason};

        let strict = directive.is_strict_transcript();
        let strict_degraded = |reason: &str, active: Option<&locus_kit::encoder_model_store::EncoderModelRow>, query_dimension: Option<usize>, fresh_head_candidates: usize| {
            let mut report = CrossEncoderReport::degraded(directive, reason, limits);
            report.strict_transcript = Some(stage::StrictTranscriptEvidence {
                available: false,
                reason: Some(reason.to_string()),
                active_model_id: active.map(|row| row.model_id.clone()),
                active_model_version: active.map(|row| row.model_version.clone()),
                query_dimension,
                fresh_head_candidates,
                scored_head_candidates: 0,
                classifier_profile_id: None,
                classifier_model_revision: None,
                validated_pool_limit: None,
                validated_head_limit: None,
                validated_spans_limit: None,
                validated_rrf_k: None,
                serving_generation: None,
                freshness_verified: false,
            });
            report
        };

        if directive.action != RerankAction::Apply {
            return (HashMap::new(), None, CrossEncoderReport::bypassed(directive), false);
        }
        let (Some(profile), Some(limits)) = (profile, limits) else {
            let report = if strict { strict_degraded(reason::PROFILE_UNKNOWN, None, None, 0) } else { CrossEncoderReport::degraded(directive, reason::PROFILE_UNKNOWN, None) };
            return (HashMap::new(), None, report, true);
        };
        let requested_pool = limits.pool.min(candidates.len());
        let strict_pool = if strict {
            stage::strict_transcript_pool(&candidates[..requested_pool])
        } else {
            candidates[..requested_pool].to_vec()
        };
        // The rows the strict recipe admits; None on the ordinary path.
        let eligible: Option<HashSet<String>> =
            if strict { Some(strict_pool.iter().map(|h| h.id.clone()).collect()) } else { None };
        if strict && strict_pool.is_empty() {
            return (HashMap::new(), eligible, strict_degraded(reason::STRICT_TRANSCRIPT_INELIGIBLE, None, None, 0), true);
        }
        let supplied_query = request.query_text.as_deref().unwrap_or("");
        // The strict classifier receives the caller's original query bytes;
        // only the ordinary path trims it.
        let query = if strict { supplied_query.to_string() } else { supplied_query.trim().to_string() };
        if query.trim().is_empty() {
            if strict {
                return (HashMap::new(), eligible, strict_degraded(reason::NO_QUERY_TEXT, None, None, 0), true);
            }
            return (HashMap::new(), None, CrossEncoderReport::degraded(directive, reason::NO_QUERY_TEXT, Some(limits)), true);
        }
        // Strict transcript recall reads the actual registry row.  The
        // ordinary convenience accessor supplies a floor model on error and
        // is deliberately not used here: strictness must not activate, seed,
        // or infer an encoder.
        let active_row = if strict {
            let Some(storage) = self.storages.get(handle) else {
                return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_SOURCE_UNAVAILABLE, None, None, 0), true);
            };
            match locus_kit::encoder_model_store::EncoderModelStore::new(Arc::clone(storage)).active() {
                Ok(Some(row)) => row,
                _ => return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_SOURCE_UNAVAILABLE, None, None, 0), true),
            }
        } else {
            // Unused outside the strict branch; this value is never derived
            // from the floor profile.
            Self::default_encoder_model_row(false)
        };
        // Read once: the strict scoring below uses the source checked here.
        let strict_source = if strict { self.span_rerank_source(handle) } else { None };
        if strict {
            let active_spec = crate::span_rerank::encoder_spec_from_row(&active_row);
            let pinned = EncoderModelSpec {
                model_id: EncoderModelSeed::MODEL_ID.to_string(), model_version: EncoderModelSeed::MODEL_VERSION.to_string(),
                dim: EncoderModelSeed::DIM, query_prefix: EncoderModelSeed::QUERY_PREFIX.to_string(), doc_prefix: EncoderModelSeed::DOC_PREFIX.to_string(),
                pooling: corpus_kit::encoder::Pooling::Cls, tokenizer_hash: EncoderModelSeed::TOKENIZER_HASH.to_string(),
                window_words: EncoderModelSeed::WINDOW_WORDS, overlap_divisor: EncoderModelSeed::OVERLAP_DIVISOR,
                max_spans: EncoderModelSeed::MAX_SPANS, max_sequence: EncoderModelSeed::MAX_SEQUENCE,
            };
            let source = strict_source.as_ref();
            if profile != &CrossEncoderProfile::minilm_l6()
                || CrossEncoderProfile::MINILM_L6_REVISION
                    != "233902d25c440f23af6f7d6e94d2946bac0bee0a"
                || active_spec != pinned
                || limits != CrossEncoderLimits::from_profile(profile)
                || source.and_then(|s| s.encoder.model_spec()).as_ref() != Some(&pinned)
                || source.map(|s| s.encoder.model_id()) != Some(pinned.model_id.as_str())
                || source.map(|s| s.store.is_strict_synapse_authority()) != Some(true)
            {
                return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_PROFILE_MISMATCH, Some(&active_row), None, 0), true);
            }
        }
        // The lane hands back the resident scorer, loading it when this is the
        // first rerank or the first after an idle release (`cold_load`), or
        // the reason the lane is off or temporarily unavailable.
        let (scorer, cold_load) = match self.pair_scorer_for(handle, now_millis, lane) {
            Ok(loaded) => loaded,
            Err(why) => {
                if strict {
                    return (HashMap::new(), eligible.clone(), strict_degraded(&why, Some(&active_row), None, 0), true);
                }
                return (HashMap::new(), None, CrossEncoderReport::degraded(directive, &why, Some(limits)), true);
            }
        };

        // `Instant::now()` reads here are telemetry only (`stage_millis`); they never
        // feed the hit order or the scores. Same pattern as QueueKit's drain loop,
        // which reads `Instant::now()` inside its flush header without violating the
        // engine-determinism rule.
        let started = std::time::Instant::now();
        let pool = strict_pool.len();
        let head = limits.head.min(pool);
        let head_ids: Vec<String> = strict_pool[..head].iter().map(|h| h.id.clone()).collect();

        if let Some(source) = strict_source.as_ref() {
            let query_vector = match source.encoder.encode_query(&query) {
                Ok(vector) if vector.len() == EncoderModelSeed::DIM && vector.iter().all(|value| value.is_finite()) => vector,
                _ => return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_QUERY_INVALID, Some(&active_row), None, 0), true),
            };
            let snapshot = match source.store.strict_span_vector_snapshot(&head_ids, source.encoder.model_id()) {
                Ok(snapshot) if snapshot.malformed_rows.is_empty() => snapshot,
                Ok(_) => return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_SPANS_STALE, Some(&active_row), Some(query_vector.len()), 0), true),
                Err(_) => return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_SPANS_UNAVAILABLE, Some(&active_row), Some(query_vector.len()), 0), true),
            };
            // Revalidate the receipt before scoring. Unlike a second data
            // read, this proves that all selected rows still belong to the
            // exact serving generation the snapshot observed.
            match source.store.revalidates_strict_span_vector_snapshot(&snapshot) {
                Ok(true) => {}
                _ => return (HashMap::new(), eligible.clone(), strict_degraded(reason::SERVING_STATE_CHANGED, Some(&active_row), Some(query_vector.len()), 0), true),
            }
            // Prove all heads have usable, fresh source spans before invoking
            // the classifier.  Then score one complete pair batch so a later
            // candidate cannot leave a partially-classified strict request.
            let mut candidate_spans: Vec<(String, Vec<String>)> = Vec::with_capacity(head);
            for (index, hit) in strict_pool[..head].iter().enumerate() {
                let Some(content) = hit.drawer.as_ref().map(|drawer| drawer.content.as_str()) else {
                    return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_SPANS_UNAVAILABLE, Some(&active_row), Some(query_vector.len()), index), true);
                };
                let rows = match snapshot.rows.get(&hit.id) {
                    Some(rows) => rows,
                    None => return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_SPANS_UNAVAILABLE, Some(&active_row), Some(query_vector.len()), index), true),
                };
                let spans = match stage::select_strict_spans(content, rows, &query_vector, limits.spans, &crate::span_content_version::span_content_version(content)) {
                    Ok(spans) => spans,
                    Err(why) => return (HashMap::new(), eligible.clone(), strict_degraded(why, Some(&active_row), Some(query_vector.len()), index), true),
                };
                candidate_spans.push((hit.id.clone(), spans));
            }
            let refs: Vec<&str> = candidate_spans.iter().flat_map(|(_, spans)| spans.iter().map(String::as_str)).collect();
            let values = match scorer.score(&query, &refs) {
                Ok(values) if values.len() == refs.len() && values.iter().all(|value| value.is_finite()) => values,
                _ => return (HashMap::new(), eligible.clone(), strict_degraded(reason::STRICT_PARTIAL_CLASSIFIER, Some(&active_row), Some(query_vector.len()), 0), true),
            };
            // A generation or encoder swap during classifier work invalidates
            // the complete strict receipt. Refuse rather than publishing a
            // result scored from an obsolete serving lane.
            let active_unchanged = self.storages.get(handle).and_then(|storage| {
                locus_kit::encoder_model_store::EncoderModelStore::new(Arc::clone(storage))
                    .active().ok().flatten()
            }).as_ref() == Some(&active_row);
            if !active_unchanged
                || !matches!(source.store.revalidates_strict_span_vector_snapshot(&snapshot), Ok(true)) {
                return (HashMap::new(), eligible.clone(), strict_degraded(reason::SERVING_STATE_CHANGED, Some(&active_row), Some(query_vector.len()), head), true);
            }
            let mut logits: HashMap<String, Vec<f32>> = HashMap::new();
            let mut offset = 0usize;
            for (id, spans) in candidate_spans {
                let end = offset + spans.len();
                logits.insert(id, values[offset..end].to_vec());
                offset = end;
            }
            let best: HashMap<String, f32> = logits.iter()
                .filter_map(|(id, values)| values.iter().copied().reduce(f32::max).map(|b| (id.clone(), b)))
                .collect();
            let report = CrossEncoderReport {
                status: crate::cross_encoder_stage::CrossEncoderStatus::Applied, requested: true, reason: directive.reason.clone(),
                profile_id: directive.profile_id.clone(), model_version: Some(profile.model_version.clone()), backend: Some(scorer.backend().to_string()),
                pool, head, spans: limits.spans, scored: head, cold_load, stage_millis: Some(started.elapsed().as_millis() as u64),
                strict_transcript: Some(stage::StrictTranscriptEvidence {
                    available: true,
                    reason: None,
                    active_model_id: Some(active_row.model_id),
                    active_model_version: Some(active_row.model_version),
                    query_dimension: Some(query_vector.len()),
                    fresh_head_candidates: head,
                    scored_head_candidates: head,
                    classifier_profile_id: Some(profile.model_id.clone()),
                    classifier_model_revision: Some(
                        CrossEncoderProfile::MINILM_L6_REVISION.to_string(),
                    ),
                    validated_pool_limit: Some(limits.pool),
                    validated_head_limit: Some(limits.head),
                    validated_spans_limit: Some(limits.spans),
                    validated_rrf_k: Some(profile.rrf_k),
                    serving_generation: Some(snapshot.serving_generation),
                    freshness_verified: true,
                }),
                effort: None,
                candidate_pick: None,
            };
            return (best, eligible, report, false);
        }

        // Span rows and the query vector come from the registered span rerank
        // source when there is one; a read failure only means the windowed
        // fallback in `select_spans` is used, never a degrade.
        let mut rows: HashMap<String, Vec<crate::span_rerank::SpanRerankVector>> = HashMap::new();
        let mut query_vector: Option<Vec<f32>> = None;
        if let Some(source) = self.span_rerank_source(handle) {
            if !head_ids.is_empty() {
                if let Ok(vector) = source.encoder.encode_query(&query) {
                    if !vector.is_empty() {
                        rows = source.store.span_vectors(&head_ids, source.encoder.model_id()).unwrap_or_default();
                        query_vector = Some(vector);
                    }
                }
            }
        }
        let (window_words, overlap_divisor) = self
            .span_encoders
            .get(handle)
            .map(|e| (e.spec().window_words, e.spec().overlap_divisor))
            .unwrap_or_else(|| {
                let floor = EncoderModelSpec::floor();
                (floor.window_words, floor.overlap_divisor)
            });

        let mut logits: HashMap<String, Vec<f32>> = HashMap::new();
        let mut scored = 0usize;
        for hit in &strict_pool[..head] {
            let Some(content) = hit.drawer.as_ref().map(|d| d.content.as_str()) else { continue };
            let spans = stage::select_spans(
                content,
                rows.get(&hit.id).map(Vec::as_slice),
                query_vector.as_deref(),
                limits.spans,
                window_words,
                overlap_divisor,
            );
            if spans.is_empty() {
                continue;
            }
            let refs: Vec<&str> = spans.iter().map(String::as_str).collect();
            match scorer.score(&query, &refs) {
                Ok(values) => {
                    if !values.is_empty() {
                        scored += 1;
                    }
                    logits.insert(hit.id.clone(), values);
                }
                Err(e) => {
                    eprintln!(
                        "mootx01 cross encoder: estate {} scoring failed ({e}); the cross column stays unscored",
                        uuid_to_str(&handle.estate_uuid)
                    );
                    return (HashMap::new(), None, CrossEncoderReport::degraded(directive, reason::SCORER_FAILED, Some(limits)), true);
                }
            }
        }
        // The column: each scored candidate's best logit over its spans.
        let best: HashMap<String, f32> = logits.iter()
            .filter_map(|(id, values)| values.iter().copied().reduce(f32::max).map(|b| (id.clone(), b)))
            .collect();
        let report = CrossEncoderReport {
            status: crate::cross_encoder_stage::CrossEncoderStatus::Applied,
            requested: true,
            reason: directive.reason.clone(),
            profile_id: directive.profile_id.clone(),
            model_version: Some(profile.model_version.clone()),
            backend: Some(scorer.backend().to_string()),
            pool,
            head,
            spans: limits.spans,
            scored,
            cold_load,
            stage_millis: Some(started.elapsed().as_millis() as u64),
            strict_transcript: None,
            effort: None,
            candidate_pick: None,
        };
        (best, None, report, false)
    }
}
