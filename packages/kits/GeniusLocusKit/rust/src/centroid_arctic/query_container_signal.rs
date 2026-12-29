// centroid_arctic/query_container_signal.rs — the container signal read over published Arctic centroids.

use std::collections::HashMap;

use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use uuid::Uuid;

use crate::signal_read::{signal_underlying, SignalContainerEvidence, SignalKind, SignalReadCoverage, SignalReadError, SignalReadItem,
    SignalReadReceipt, SignalReadResult, SignalScope, SignalSelector};
use crate::{EstateCoordinator, EstateHandle};
use super::checkpoint_keys::{centroid_id, centroid_stream};
use super::container_checkpoint::ContainerCheckpoint;

impl EstateCoordinator {
    /// `query_container_signal_scoped` over the whole estate.
    pub fn query_container_signal(&self, handle: &EstateHandle, query: &str,
        filter: &Filter, limit: usize, budget: Option<usize>)
        -> Result<SignalReadResult, SignalReadError> {
        self.query_container_signal_scoped(handle, query, filter, limit, budget, SignalScope::Estate)
    }

    /// Read published container centroids for `query` within `scope`. The limit, budget and
    /// query are checked first, as Swift does; then a stale handle (closed or never opened)
    /// fails with `Underlying` carrying `EstateNotOpen`'s text and mounts nothing.
    pub fn query_container_signal_scoped(&self, handle: &EstateHandle, query: &str,
        filter: &Filter, limit: usize, budget: Option<usize>, scope: SignalScope)
        -> Result<SignalReadResult, SignalReadError> {
        if !(1..=256).contains(&limit) { return Err(SignalReadError::InvalidLimit(limit)); }
        if let Some(budget) = budget {
            if !(1..=256).contains(&budget) { return Err(SignalReadError::InvalidBudget(budget)); }
        }
        if query.trim().is_empty() { return Err(SignalReadError::EmptyQuery); }
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let started = std::time::Instant::now();
        let frontier = budget.unwrap_or((limit * 4).clamp(64, 256));
        let selector = SignalSelector { kind: SignalKind::Centroid,
            model: "arctic".into(), scope: scope.clone() };
        let result = |items: Vec<SignalReadItem>, model_id: Option<String>,
                      generation: Option<i64>, reason: &str| {
            let available = model_id.is_some();
            SignalReadResult { result_kind: "containers".into(), items: items.clone(),
                read_receipt: SignalReadReceipt {
                    requested_signal: selector.clone(), applied_signal: available.then_some(selector.clone()),
                    resolved_model_id: model_id, representation: available.then(|| "arctic-centroid-fp32".into()),
                    generation: generation.map(|value| value.to_string()), scope_generations: None,
                    scope: scope.clone(), candidate_origin: "selected_signal".into(),
                    coverage: SignalReadCoverage { eligible: None, indexed: None,
                        returned: items.len(), complete: Some(false) },
                    availability: if available { "available" } else { "missing" }.into(),
                    reason: Some(reason.into()), fallback: "none".into(),
                    elapsed_milliseconds: started.elapsed().as_secs_f64() * 1000.0,
                    actual_budget: frontier,
                } }
        };
        let Some(encoder) = self.registered_span_encoder(handle) else {
            return Ok(result(Vec::new(), None, None, "no_published_provider"));
        };
        let Some(vectors) = self.vector_store_for(handle) else {
            return Ok(result(Vec::new(), None, None, "no_published_provider"));
        };
        if self.is_frozen_handle(handle) {
            return Ok(result(Vec::new(), None, None, "frozen_checkpoints_unavailable"));
        }
        let query_vector = encoder.encode_query(query)
            .map_err(signal_underlying)?;
        if query_vector.is_empty() { return Ok(result(Vec::new(), None, None, "query_vector_unavailable")); }
        let model_id = &encoder.spec().model_id;
        let generation = vectors.serving_generation(model_id)
            .map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        let current = self.container_cohorts(handle, model_id, 10_000_000, &scope)?;
        let checkpoints = self.fact_checkpoints(handle)
            .map_err(signal_underlying)?;
        let mut frame = RecallFrame::new(vec![filter.clone()]);
        frame.hydration_level = HydrationLevel::Structured;
        let mut accepted: HashMap<String, (ContainerCheckpoint, Vec<String>)> = HashMap::new();
        for (node_id, cohort) in current {
            let Some(bytes) = checkpoints.read(&centroid_id(&node_id), &centroid_stream())
                .map_err(signal_underlying)? else { continue; };
            let Ok(checkpoint) = serde_json::from_slice::<ContainerCheckpoint>(&bytes) else { continue; };
            if checkpoint.model_id != *model_id || checkpoint.span_generation != generation
                || checkpoint.revision != cohort.revision || checkpoint.distinct_source_count < 3
                // The revision digests every member's id, placement, content version
                // and span count, so with the member count it proves the checkpoint
                // was folded from today's exact cohort.
                || checkpoint.distinct_source_count != cohort.source_ids.len() { continue; }
            // cohort.source_ids are live members: container_cohorts drops CorpusKit-tombstoned
            // drawers before the revision is built, so a matching checkpoint names no tombstoned representative.
            let admitted = estate.get_drawers_matching_frame(&cohort.source_ids, &frame)
                .map_err(signal_underlying)?;
            let mut ids: Vec<_> = admitted.admissible.into_iter().map(|row| row.id).collect();
            ids.sort();
            if !ids.is_empty() { accepted.insert(node_id, (checkpoint, ids)); }
        }
        let allowed: HashMap<_, _> = accepted.iter().map(|(id, (checkpoint, _))|
            (id.clone(), checkpoint.revision.clone())).collect();
        let hits = vectors.nearest_containers(&query_vector, model_id, generation, &allowed, frontier)
            .map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        frame.hydration_level = HydrationLevel::Full;
        let nodes = estate.node_store().ok_or_else(|| SignalReadError::Underlying("no node store".into()))?;
        let mut items = Vec::new();
        for hit in hits.into_iter().take(limit) {
            let Some((checkpoint, ids)) = accepted.get(&hit.node_id) else { continue; };
            let Ok(uuid) = Uuid::parse_str(&hit.node_id) else { continue; };
            let Some(node) = nodes.get_node(uuid)
                .map_err(signal_underlying)? else { continue; };
            if node.lifecycle != 0 || node.depth == 0 { continue; }
            let hydrated = estate.get_drawers_matching_frame(&ids[..ids.len().min(3)], &frame)
                .map_err(signal_underlying)?;
            let representatives: Vec<_> = hydrated.admissible.into_iter().map(|row|
                SignalReadItem { id: row.id, room: row.parent_node_id,
                    content: row.content, score: hit.score as f64, container: None, topic: None }).collect();
            if representatives.is_empty() { continue; }
            items.push(SignalReadItem { id: hit.node_id,
                room: node.parent_id.map(|id| id.to_string().to_lowercase()).unwrap_or_default(),
                content: node.display_name, score: hit.score as f64,
                container: Some(SignalContainerEvidence {
                    distinct_source_count: checkpoint.distinct_source_count,
                    span_count: checkpoint.span_count, representative_sources: representatives,
                }), topic: None });
        }
        if vectors.serving_generation(model_id)
            .map_err(|e| SignalReadError::Underlying(format!("{e:?}")))? != generation {
            return Err(SignalReadError::Underlying("span generation changed".into()));
        }
        Ok(result(items, Some(model_id.clone()), Some(generation), "bounded_candidate_frontier"))
    }
}
