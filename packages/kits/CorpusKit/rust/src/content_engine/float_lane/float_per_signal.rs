// One function of 244 lines; it stays whole under the small-files conversion's no-logic-change rule.
// float_per_signal.rs: one pass of the per-signal float lane.

use super::*;
use super::emit_engine_metric::emit_engine_metric;
use crate::corpus::FloatLaneOutcome;
use synapsekit::engine::metric::FloatMetric;

impl CorpusContentEngine {
    /// One pass of the per-signal float lane. Tombstoned content is dropped
    /// (ruling R-71, point 2): a scoped read drops tombstoned ids from its scope
    /// before reading rows; an unscoped read drops them after per-content
    /// aggregation and re-fetches a doubled candidate count while fewer than
    /// `limit` live ids remain and the fetch came back full.
    pub(super) fn float_per_signal(
        &self,
        query: &str,
        limit: usize,
        nearest: bool,
        metric: FloatMetric,
        selected_model_id: Option<&str>,
        admitted_content_ids: Option<&HashSet<CorpusContentId>>,
        // Model id → the query's embedding the caller already made; a slot it
        // names skips `embed_float`, any other slot embeds `query` itself.
        query_vectors: Option<&HashMap<String, Vec<f32>>>,
        // The `_within` reads: restricts the ranked rows to these content ids
        // BEFORE the top-`limit` cut. A whole-content engine reads the scope's
        // rows by id (`scoped_float_matches`) and ranks every one of them; a
        // passage engine's nearest read takes the admitted scan.
        scope: Option<&HashSet<CorpusContentId>>,
    ) -> Vec<(String, FloatLaneOutcome)> {
        // A passage engine's scoped nearest read is the admitted scan, which
        // maps each passage key to its content id before admitting it.
        let scope_by_id = scope.is_some()
            && matches!(self.configuration.index_unit(), CorpusIndexUnitPolicy::WholeContent);
        let selected_slots: Vec<_> = self.slots.iter().enumerate()
            .filter(|(_, slot)| selected_model_id.is_none_or(|model| slot.model_id == model))
            .collect();
        if limit == 0 || query.is_empty() {
            return selected_slots.iter()
                .map(|(_, s)| (s.model_id.clone(), FloatLaneOutcome::EmptyQuery))
                .collect();
        }
        // Consume the forced-error seam for the DEFAULT slot (nearest only).
        let mut forced_default: Option<FloatLaneOutcome> = None;
        if nearest && selected_slots.iter().any(|(index, _)| *index == 0) {
            #[cfg(feature = "canonical-test-seams")]
            let forced_provider_opt_out = self
                .forced_float_provider_opt_out
                .swap(false, Ordering::AcqRel);
            #[cfg(not(feature = "canonical-test-seams"))]
            let forced_provider_opt_out = false;
            if forced_provider_opt_out {
                emit_engine_metric("corpus.float_lane.dark_provider", 1.0);
                forced_default = Some(FloatLaneOutcome::UnavailableProviderOptOut);
            } else if let Ok(mut guard) = self.forced_float_error.lock() {
                if let Some(message) = guard.take() {
                    emit_engine_metric("corpus.float_lane.store_error", 1.0);
                    forced_default = Some(FloatLaneOutcome::StoreError(message));
                }
            }
        }
        let mut results = Vec::with_capacity(selected_slots.len());
        'signals: for (slot_index, slot) in selected_slots {
            let model_id = slot.model_id.clone();
            if slot_index == 0 {
                if let Some(forced) = forced_default.take() {
                    results.push((model_id, forced));
                    continue;
                }
            }
            // An empty scope ranks nothing; it is not a dark lane.
            if scope.is_some_and(|s| s.is_empty()) {
                results.push((model_id, FloatLaneOutcome::Hits(Vec::new())));
                continue;
            }
            let held = query_vectors.and_then(|m| m.get(&model_id)).filter(|v| !v.is_empty()).cloned();
            let probe = {
                let handle = slot.handle.lock().unwrap();
                match held.map_or_else(|| handle.provider().embed_float(query), Ok) {
                    Ok(v) if v.is_empty() => {
                        emit_engine_metric("corpus.float_lane.dark_provider", 1.0);
                        results.push((model_id, FloatLaneOutcome::UnavailableProviderOptOut));
                        continue;
                    }
                    Ok(v) => v,
                    Err(synapsekit::SynapseKitError::EmbedFloatVocabMiss(_)) => {
                        emit_engine_metric("corpus.float_lane.dark_vocab_miss", 1.0);
                        results.push((model_id, FloatLaneOutcome::UnavailableNoVocabHit));
                        continue;
                    }
                    Err(_) => {
                        emit_engine_metric("corpus.float_lane.dark_provider", 1.0);
                        results.push((model_id, FloatLaneOutcome::UnavailableProviderOptOut));
                        continue;
                    }
                }
            };
            let ri = synapsekit::RIRepresentation::for_model_id(&model_id)
                .filter(|profile| *profile != synapsekit::RIRepresentation::Fp32_2048);
            // Scoped reads drop tombstoned ids from the scope before any row is
            // read (ruling R-71, point 2). A scope whose every id is tombstoned
            // ranks nothing and reports the no-rows outcome, as an empty read does.
            let live_scope: Option<HashSet<CorpusContentId>> = match scope {
                None => None,
                Some(scope) => {
                    let removed = match self.removed_among(scope) {
                        Ok(removed) => removed,
                        Err(error) => {
                            emit_engine_metric("corpus.float_lane.store_error", 1.0);
                            results.push((model_id, FloatLaneOutcome::StoreError(format!("{error:?}"))));
                            continue 'signals;
                        }
                    };
                    let live: HashSet<CorpusContentId> = scope
                        .iter()
                        .filter(|id| !removed.contains(*id))
                        .cloned()
                        .collect();
                    if live.is_empty() {
                        emit_engine_metric("corpus.float_lane.dark_no_rows", 1.0);
                        results.push((model_id, FloatLaneOutcome::UnavailableNoFloatRows));
                        continue 'signals;
                    }
                    Some(live)
                }
            };
            // A passage engine's scoped nearest read admits the live scope; an
            // unscoped read keeps the caller's admitted set.
            let admitted_for_read: Option<&HashSet<CorpusContentId>> =
                if live_scope.is_some() && !scope_by_id && nearest {
                    live_scope.as_ref()
                } else {
                    admitted_content_ids
                };
            // One candidate fetch of `k` rows. The whole-content scoped read ranks
            // every live scope row and ignores `k`.
            let fetch = |k: usize| -> Result<Vec<synapsekit::vector_store::VectorMatch>, synapsekit::SynapseKitError> {
                if let (true, Some(live)) = (scope_by_id, live_scope.as_ref()) {
                    self.scoped_float_matches(&probe, &model_id, live, nearest, metric)
                } else if scope.is_some() && !nearest {
                    Err(synapsekit::SynapseKitError::InvalidPayload(
                        "scoped farthest reads need whole-content units; this engine indexes passages".into()))
                } else if nearest {
                    if let Some(profile) = ri {
                        if metric != FloatMetric::Cosine {
                            Err(synapsekit::SynapseKitError::InvalidPayload("RI representation requires cosine".into()))
                        } else {
                            self.vector_store.find_nearest_ri_representation(
                                &probe, profile, k,
                                |item| admitted_for_read.map_or(true, |admitted|
                                    admitted.contains(content_id_from_item_key(item))))
                        }
                    } else if let Some(admitted) = admitted_for_read {
                        self.vector_store.find_nearest_float_accepting(
                            &probe, &model_id, k, metric,
                            &|item| admitted.contains(content_id_from_item_key(item)))
                    } else {
                        self.vector_store.find_nearest_float(&probe, &model_id, k, metric)
                    }
                } else if ri.is_some() {
                    Err(synapsekit::SynapseKitError::InvalidPayload(
                        "RI int8 profiles support cosine nearest reads only".into()))
                } else {
                    self.vector_store.find_farthest_float(&probe, &model_id, k, metric)
                }
            };
            // Unscoped reads fetch four times `limit`, saturating at usize::MAX.
            // A full fetch that leaves fewer than `limit` live ids doubles the
            // count (ruling R-71, limit honesty); overflow reports StoreError
            // for this signal. A scoped read ranks its whole live scope in one
            // pass, so it never widens.
            let widen = scope.is_none();
            let mut k = candidate_window::initial(limit, 0);
            let by_content: BTreeMap<String, f32> = loop {
                let matches = match fetch(k) {
                    Ok(m) => m,
                    Err(e) => {
                        emit_engine_metric("corpus.float_lane.store_error", 1.0);
                        results.push((model_id, FloatLaneOutcome::StoreError(format!("{e:?}"))));
                        continue 'signals;
                    }
                };
                if matches.is_empty() {
                    emit_engine_metric("corpus.float_lane.dark_no_rows", 1.0);
                    results.push((model_id, FloatLaneOutcome::UnavailableNoFloatRows));
                    continue 'signals;
                }
                let full = matches.len() >= k;
                let mut by_content: BTreeMap<String, f32> = BTreeMap::new();
                for m in &matches {
                    let id = content_id_from_item_key(&m.item_id).to_string();
                    let similarity = 1.0 - (m.distance as f32) / 10_000.0;
                    let entry =
                        by_content
                            .entry(id)
                            .or_insert(if nearest { f32::MIN } else { f32::MAX });
                    if nearest {
                        if similarity > *entry {
                            *entry = similarity;
                        }
                    } else if similarity < *entry {
                        *entry = similarity;
                    }
                }
                // Tombstoned content leaves the lane after per-content aggregation.
                let ids: HashSet<String> = by_content.keys().cloned().collect();
                let removed = match self.removed_among(&ids) {
                    Ok(removed) => removed,
                    Err(error) => {
                        emit_engine_metric("corpus.float_lane.store_error", 1.0);
                        results.push((model_id, FloatLaneOutcome::StoreError(format!("{error:?}"))));
                        continue 'signals;
                    }
                };
                by_content.retain(|id, _| !removed.contains(id));
                if widen && full && by_content.len() < limit {
                    k = match candidate_window::doubled(k) {
                        Some(next) => next,
                        None => {
                            emit_engine_metric("corpus.float_lane.store_error", 1.0);
                            results.push((model_id, FloatLaneOutcome::StoreError(format!(
                                "{:?}",
                                CorpusKitError::StoreUnavailable(candidate_window::OVERFLOW_MESSAGE.into())
                            ))));
                            continue 'signals;
                        }
                    };
                    continue;
                }
                break by_content;
            };
            if by_content.is_empty() {
                emit_engine_metric("corpus.float_lane.dark_no_rows", 1.0);
                results.push((model_id, FloatLaneOutcome::UnavailableNoFloatRows));
                continue;
            }
            let mut ranked: Vec<(String, f32)> = by_content.into_iter().collect();
            ranked.sort_by(|a, b| {
                let ord = if nearest {
                    b.1.partial_cmp(&a.1)
                } else {
                    a.1.partial_cmp(&b.1)
                };
                ord.unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.0.cmp(&b.0))
            });
            ranked.truncate(limit);
            emit_engine_metric("corpus.float_lane.hit", ranked.len() as f64);
            results.push((model_id, FloatLaneOutcome::Hits(ranked)));
        }
        results
    }
}
