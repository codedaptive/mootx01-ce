// centroid_arctic/query_arctic_signal.rs — the Arctic span-lane signal read.

use std::collections::{HashMap, HashSet};

use corpus_kit::ArcticSpanReader;
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};

use crate::signal_read::{signal_underlying, SignalKind, SignalReadCoverage, SignalReadError, SignalReadItem, SignalReadReceipt,
    SignalReadResult, SignalScope, SignalSelector};
use crate::span_content_version::span_content_version;
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// Query the stored Arctic span lane without a BM25 shortlist.
    pub fn query_arctic_signal(&self, handle: &EstateHandle, query: &str,
                               filter: &Filter, limit: usize, budget: Option<usize>)
                               -> Result<SignalReadResult, SignalReadError> {
        if !(1..=256).contains(&limit) { return Err(SignalReadError::InvalidLimit(limit)); }
        if let Some(budget) = budget {
            if !(1..=256).contains(&budget) { return Err(SignalReadError::InvalidBudget(budget)); }
        }
        if query.trim().is_empty() { return Err(SignalReadError::EmptyQuery); }
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let started = std::time::Instant::now();
        let frontier = budget.unwrap_or((limit * 4).clamp(64, 256));
        let selector = SignalSelector { kind: SignalKind::Dense, model: "arctic".into(), scope: SignalScope::Estate };
        let result = |availability: &str, reason: &str, model_id: Option<String>,
                      generation: Option<String>, items: Vec<SignalReadItem>| {
            let available = model_id.is_some();
            SignalReadResult { result_kind: "sources".into(), items: items.clone(),
                read_receipt: SignalReadReceipt {
                    requested_signal: selector.clone(), applied_signal: available.then_some(selector.clone()),
                    resolved_model_id: model_id, representation: available.then(|| "arctic-int8-span".into()),
                    generation, scope_generations: None, scope: SignalScope::Estate,
                    candidate_origin: "selected_signal".into(),
                    coverage: SignalReadCoverage { eligible: None, indexed: None,
                        returned: items.len(), complete: Some(false) },
                    availability: availability.into(), reason: Some(reason.into()), fallback: "none".into(),
                    elapsed_milliseconds: started.elapsed().as_secs_f64() * 1000.0, actual_budget: frontier,
                },
            }
        };
        let Some(encoder) = self.registered_span_encoder(handle) else {
            return Ok(result("missing", "no_published_provider", None, None, Vec::new()));
        };
        let Some(vectors) = self.vector_store_for(handle) else {
            return Ok(result("missing", "no_published_provider", None, None, Vec::new()));
        };
        let query_vector = encoder.encode_query(query)
            .map_err(signal_underlying)?;
        if query_vector.is_empty() {
            return Ok(result("missing", "query_vector_unavailable", None, None, Vec::new()));
        }
        let mut frame = RecallFrame::new(vec![filter.clone()]);
        frame.hydration_level = HydrationLevel::Structured;
        let live = self.live_content_filter(handle);
        let mut versions = HashMap::new();
        let mut cursor: Option<String> = None;
        loop {
            let page = estate.active_drawers_after(cursor.as_deref(), 256)
                .map_err(signal_underlying)?;
            if page.is_empty() { break; }
            cursor = page.last().map(|row| row.id.clone());
            let ids: Vec<String> = page.iter().map(|row| row.id.clone()).collect();
            let admitted = estate.get_drawers_matching_frame(&ids, &frame)
                .map_err(signal_underlying)?;
            let allowed: HashSet<_> = admitted.admissible.into_iter().map(|row| row.id).collect();
            let mut page_ids: HashSet<String> = HashSet::new();
            for row in &page {
                let tier = (row.adjective_bitmap >> 6) & 0x3f;
                if allowed.contains(&row.id) && (row.adjective_bitmap & 0x3f) <= 3
                    && (tier == 0 || tier == 16) {
                    page_ids.insert(row.id.clone());
                }
            }
            // CorpusKit-tombstoned drawers are dropped here, before ArcticSpanReader::read cuts
            // the frontier, so the frontier is spent on live sources.
            let removed = live.removed_among(&page_ids).map_err(signal_underlying)?;
            for row in &page {
                if page_ids.contains(&row.id) && !removed.contains(&row.id) {
                    versions.insert(row.id.clone(), span_content_version(&row.content));
                }
            }
            if page.len() < 256 { break; }
        }
        let hits = ArcticSpanReader::new(vectors).read(&query_vector, &encoder.spec().model_id,
            &versions, frontier).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        frame.hydration_level = HydrationLevel::Full;
        let ids: Vec<String> = hits.iter().map(|hit| hit.source_id.clone()).collect();
        let hydrated = estate.get_drawers_matching_frame(&ids, &frame)
            .map_err(signal_underlying)?;
        let by_id: HashMap<_, _> = hydrated.admissible.into_iter().map(|row| (row.id.clone(), row)).collect();
        let items: Vec<_> = hits.iter().filter_map(|hit| {
            let row = by_id.get(&hit.source_id)?;
            if span_content_version(&row.content) != hit.content_version { return None; }
            Some(SignalReadItem { id: row.id.clone(), room: row.parent_node_id.clone(),
                content: row.content.clone(), score: hit.score as f64, container: None, topic: None })
        }).take(limit).collect();
        Ok(result("available", "bounded_candidate_frontier",
            Some(encoder.spec().model_id.clone()), hits.first().map(|hit| hit.generation.to_string()), items))
    }
}
