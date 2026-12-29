// signal_read/query_signal.rs — EstateCoordinator::query_signal, the stored-signal read
// router and the RI estate lane.
// Kept whole past 150 lines: the router is one function, and cutting it is a logic edit.

use super::{signal_underlying, SignalKind, SignalReadCoverage, SignalReadError, SignalReadItem, SignalReadReceipt,
    SignalReadRequest, SignalReadResult, SignalScope, SignalSelector};
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// Query the existing FP32 RI lane independently of fused recall. Source
    /// access and current-basis coverage are enforced before candidate ranking.
    /// `_now` is unused: the read reads no wall clock and writes no trace row,
    /// so the instant has no sink; it stays in the signature by the Rust port's explicit-instant convention.
    pub fn query_signal(&self, handle: &EstateHandle, request: SignalReadRequest, _now: i64)
        -> Result<SignalReadResult, SignalReadError> {
        use corpus_kit::FloatLaneOutcome;
        use locus_kit::filter::{HydrationLevel, RecallFrame};
        use std::collections::{HashMap, HashSet};

        let estate = self.estate_for_verb(handle)
            .map_err(signal_underlying)?;
        if request.mode != "only" { return Err(SignalReadError::InvalidMode(request.mode)); }
        if !(1..=256).contains(&request.limit) { return Err(SignalReadError::InvalidLimit(request.limit)); }
        if let Some(budget) = request.budget {
            if !(1..=256).contains(&budget) { return Err(SignalReadError::InvalidBudget(budget)); }
        }
        if request.query.trim().is_empty() { return Err(SignalReadError::EmptyQuery); }
        if request.signal.kind == SignalKind::Topic && request.signal.model == "nmf" {
            let SignalScope::Room(room_id) = &request.signal.scope else { return Err(SignalReadError::UnsupportedFilter); };
            return self.query_room_topics(handle, room_id, &request.query, &request.filter, request.limit, 3, request.budget);
        }
        if request.signal.model == "arctic" {
            if request.signal.kind == SignalKind::Dense && request.signal.scope == SignalScope::Estate {
                return self.query_arctic_signal(handle, &request.query, &request.filter, request.limit, request.budget);
            }
            if request.signal.kind == SignalKind::Centroid {
                return self.query_container_signal_scoped(handle, &request.query, &request.filter, request.limit, request.budget, request.signal.scope.clone());
            }
        }
        if request.signal.kind == SignalKind::Lexicon && request.signal.model == "ppmi" {
            let SignalScope::Wing(wing_id) = &request.signal.scope else {
                return Err(SignalReadError::UnsupportedFilter);
            };
            let cohort = self.wing_lexicon_cohort(handle, wing_id, self.wing_lexicon_budget())?;
            let ids: Vec<_> = cohort.iter().map(|source| source.id.clone()).collect();
            let mut frame = RecallFrame::new(vec![request.filter.clone()]);
            frame.hydration_level = HydrationLevel::Structured;
            let admitted = estate.get_drawers_matching_frame(&ids, &frame)
                .map_err(signal_underlying)?.admissible;
            let visible: std::collections::HashSet<_> = admitted.iter().map(|source| source.id.as_str()).collect();
            if ids.iter().any(|id| !visible.contains(id.as_str())) {
                return Ok(SignalReadResult { result_kind: "terms".into(), items: vec![],
                    read_receipt: SignalReadReceipt {
                        requested_signal: request.signal.clone(), applied_signal: None,
                        resolved_model_id: None, representation: None, generation: None, scope_generations: None,
                        scope: request.signal.scope.clone(), candidate_origin: "selected_signal".into(),
                        coverage: SignalReadCoverage { eligible: None, indexed: None, returned: 0, complete: Some(false) },
                        availability: "blocked".into(), reason: Some("scope_not_fully_authorized".into()),
                        fallback: "none".into(), elapsed_milliseconds: 0.0, actual_budget: request.limit.min(32),
                    } });
            }
            return self.query_wing_lexicon(handle, wing_id, &request.query,
                request.limit.min(request.budget.unwrap_or(32)).min(32));
        }
        if request.signal.kind == SignalKind::Dense && request.signal.model == "lsa" {
            let wings = match &request.signal.scope {
                SignalScope::Wing(id) => vec![id.clone()],
                SignalScope::Estate => self.scoped_lsa_wings(handle)?.into_iter().map(|(id, _)| id).collect(),
                SignalScope::Room(_) => Vec::new(),
            };
            if !wings.is_empty() {
                return self.query_scoped_lsa(handle, &request.query, &wings, &request.filter, request.limit, request.budget, None);
            }
        }
        let model_id = if request.signal.model == "ri" { "random-indexing-v1" }
            else { request.signal.model.as_str() };
        let representation = synapsekit::RIRepresentation::for_model_id(model_id);
        let representation_id = representation.map(|profile| {
            if profile == synapsekit::RIRepresentation::Fp32_2048 { "fp32" } else { profile.raw_value() }
        });
        let started = std::time::Instant::now();
        let frontier = request.budget.unwrap_or((request.limit * 4).clamp(64, 256));
        let result = |availability: &str, reason: Option<&str>, generation: Option<String>,
                      items: Vec<SignalReadItem>, applied: bool, actual_budget: usize| {
            SignalReadResult {
                result_kind: "sources".into(),
                read_receipt: SignalReadReceipt {
                    requested_signal: request.signal.clone(),
                    applied_signal: applied.then(|| SignalSelector {
                        kind: SignalKind::Dense, model: model_id.into(), scope: SignalScope::Estate,
                    }),
                    resolved_model_id: applied.then(|| model_id.into()),
                    representation: if applied { representation_id.map(str::to_owned) } else { None }, generation,
                    scope_generations: None, scope: request.signal.scope.clone(), candidate_origin: "selected_signal".into(),
                    coverage: SignalReadCoverage {
                        eligible: None, indexed: None, returned: items.len(), complete: Some(false),
                    },
                    availability: availability.into(), reason: reason.map(str::to_owned),
                    fallback: "none".into(), elapsed_milliseconds: started.elapsed().as_secs_f64() * 1_000.0,
                    actual_budget,
                }, items,
            }
        };
        if request.signal.kind != SignalKind::Dense || request.signal.scope != SignalScope::Estate
            || representation.is_none() {
            return Ok(result("unsupported", Some("unsupported_signal"), None, vec![], false, 0));
        }
        let Some(corpus) = self.corpus_for(handle) else {
            return Ok(result("missing", Some("no_published_provider"), None, vec![], false, 0));
        };
        let mut frame = RecallFrame::new(vec![request.filter.clone()]);
        frame.hydration_level = HydrationLevel::Structured;
        // Admission reads IDs and source filters, never a lexical/locus ranking
        // lane. Batching bounds hydrated rows; the final source hydration below
        // rechecks access before returning verbatim content.
        let mut source_ids: Vec<_> = corpus.indexed_source_ids()
            .map_err(signal_underlying)?.into_iter().collect();
        source_ids.sort();
        let mut admitted = HashSet::new();
        for batch in source_ids.chunks(256) {
            let rows = estate.get_drawers_matching_frame(batch, &frame)
                .map_err(signal_underlying)?;
            admitted.extend(rows.admissible.into_iter().map(|row| row.id));
        }
        let Some((generation, outcome, incomplete_generation)) = corpus.query_stored_signal(
            &request.query, model_id, frontier, &admitted)
            .map_err(signal_underlying)? else {
            return Ok(result("missing", Some("no_published_provider"), None, vec![], false, 0));
        };
        let Some(generation) = generation else {
            return Ok(result("dirty", Some("unpublished_generation"), None, vec![], false, frontier));
        };
        match outcome {
            FloatLaneOutcome::Hits(candidates) => {
                frame.hydration_level = HydrationLevel::Full;
                let candidate_ids: Vec<_> = candidates.iter().map(|(id, _)| id.clone()).collect();
                let filtered = estate.get_drawers_matching_frame(&candidate_ids, &frame)
                    .map_err(signal_underlying)?;
                let by_id: HashMap<_, _> = filtered.admissible.into_iter().map(|row| (row.id.clone(), row)).collect();
                let items = candidates.into_iter().filter_map(|(id, score)| {
                    by_id.get(&id).map(|drawer| SignalReadItem {
                        id: drawer.id.clone(), room: drawer.parent_node_id.clone(),
                        content: drawer.content.clone(), score: score as f64, container: None, topic: None,
                    })
                }).take(request.limit).collect();
                Ok(result("available", Some(if incomplete_generation { "incomplete_generation" }
                    else { "bounded_candidate_frontier" }), Some(generation), items, true, frontier))
            }
            FloatLaneOutcome::UnavailableNoFloatRows if incomplete_generation =>
                Ok(result("dirty", Some("incomplete_generation"), None, vec![], false, 0)),
            FloatLaneOutcome::UnavailableNoFloatRows =>
                Ok(result("missing", Some("no_float_rows"), None, vec![], false, frontier)),
            FloatLaneOutcome::UnavailableNoVocabHit =>
                Ok(result("missing", Some("query_vocabulary_miss"), None, vec![], false, frontier)),
            FloatLaneOutcome::UnavailableProviderOptOut =>
                Ok(result("missing", Some("provider_has_no_float_lane"), None, vec![], false, frontier)),
            FloatLaneOutcome::EmptyQuery => Err(SignalReadError::EmptyQuery),
            FloatLaneOutcome::StoreError(error) => Err(SignalReadError::Underlying(error)),
        }
    }
}
