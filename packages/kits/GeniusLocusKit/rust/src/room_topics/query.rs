// room_topics/query.rs — EstateCoordinator::query_room_topics, the chest/topic
// view of one room as a signal read.

use crate::signal_read::{signal_underlying, SignalContainerEvidence, SignalKind, SignalReadCoverage,
    SignalReadError, SignalReadItem, SignalReadReceipt, SignalReadResult, SignalScope,
    SignalSelector, SignalTopicEvidence};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::room_topic_store::RoomTopicStore;
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use std::collections::HashSet;
use uuid::Uuid;

impl EstateCoordinator {
    pub fn query_room_topics(&self, handle: &EstateHandle, room_id: &str, query: &str,
        filter: &Filter, limit: usize, evidence_limit: usize, budget: Option<usize>)
        -> Result<SignalReadResult, SignalReadError> {
        if !(1..=256).contains(&limit) { return Err(SignalReadError::InvalidLimit(limit)); }
        if !(1..=256).contains(&evidence_limit) { return Err(SignalReadError::InvalidLimit(evidence_limit)); }
        if let Some(value) = budget { if !(1..=256).contains(&value) { return Err(SignalReadError::InvalidBudget(value)); } }
        if query.trim().is_empty() { return Err(SignalReadError::EmptyQuery); }
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, vectors, _) = corpus.scoped_lsa_resources();
        let cohort = self.room_topic_cohort(handle, room_id, 10_000_000)?;
        let frame = RecallFrame::new(vec![filter.clone()]);
        let mut allowed = HashSet::new();
        let ids: Vec<String> = cohort.iter().map(|r| r.id.clone()).collect();
        for batch in ids.chunks(256) {
            let rows = estate.get_drawers_matching_frame(batch, &frame)
                .map_err(signal_underlying)?;
            allowed.extend(rows.admissible.into_iter().map(|r| r.id));
        }
        let frontier = budget.unwrap_or((limit * 4).clamp(64, 256));
        let read = RoomTopicStore::new(storage, vectors).query(room_id, query, frontier,
            &cohort, Some(&allowed)).map_err(SignalReadError::Underlying)?;
        let selector = SignalSelector { kind: SignalKind::Topic, model: "nmf".into(),
            scope: SignalScope::Room(room_id.to_lowercase()) };
        let mut items = Vec::new();
        if let Some(value) = &read {
            let mut full = RecallFrame::new(vec![filter.clone()]);
            full.hydration_level = HydrationLevel::Full;
            let nodes = estate.node_store().ok_or_else(|| SignalReadError::Underlying("no node store".into()))?;
            for chest in value.chests.iter().take(limit) {
                let rows = estate.get_drawers_matching_frame(&chest.source_ids, &full)
                    .map_err(signal_underlying)?;
                let representatives: Vec<_> = rows.admissible.into_iter().take(evidence_limit)
                    .map(|r| SignalReadItem { id: r.id, room: room_id.into(), content: r.content,
                        score: chest.score, container: None, topic: None }).collect();
                if representatives.is_empty() { continue; }
                let name = Uuid::parse_str(&chest.chest_id).ok().and_then(|id|
                    nodes.get_node(id).ok().flatten().map(|n| n.display_name))
                    .unwrap_or_else(|| chest.chest_id.clone());
                let labels = value.topics.iter().find(|r| r.index == chest.strongest_topic)
                    .map(|r| r.labels.clone()).unwrap_or_default();
                items.push(SignalReadItem { id: chest.chest_id.clone(), room: room_id.into(),
                    content: name, score: chest.score,
                    container: Some(SignalContainerEvidence { distinct_source_count: chest.source_ids.len(),
                        span_count: 0, representative_sources: representatives }),
                    topic: Some(SignalTopicEvidence { labels, topic_space: value.generation.clone(),
                        member_source_ids: chest.source_ids.clone() }) });
            }
        }
        let available = read.is_some();
        Ok(SignalReadResult { result_kind: "containers".into(), items: items.clone(),
            read_receipt: SignalReadReceipt {
                requested_signal: selector.clone(), applied_signal: available.then_some(selector),
                resolved_model_id: read.as_ref().map(|r| r.model_id.clone()),
                representation: available.then(|| "nmf-fp32".into()),
                generation: read.as_ref().map(|r| r.generation.clone()), scope_generations: None,
                scope: SignalScope::Room(room_id.to_lowercase()), candidate_origin: "selected_signal".into(),
                coverage: SignalReadCoverage { eligible: Some(cohort.len()),
                    indexed: available.then_some(cohort.len()), returned: items.len(),
                    complete: available.then_some(true) },
                availability: if available { "available" } else { "missing" }.into(),
                reason: Some(if available { "bounded_candidate_frontier" } else { "no_current_room_topics" }.into()),
                fallback: "none".into(), elapsed_milliseconds: 0.0, actual_budget: frontier,
            } })
    }
}
