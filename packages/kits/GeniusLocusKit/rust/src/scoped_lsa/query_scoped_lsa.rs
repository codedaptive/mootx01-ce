// scoped_lsa/query_scoped_lsa.rs — EstateCoordinator::query_scoped_lsa, the selected-wing
// LSA source read.

use crate::{EstateCoordinator, EstateHandle};
use crate::signal_read::{signal_underlying, SignalKind, SignalReadCoverage, SignalReadError, SignalReadItem,
    SignalReadReceipt, SignalReadResult, SignalScope, SignalSelector};
use corpus_kit_providers::scoped_lsa::ScopedLsaIndex;
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use std::collections::{BTreeMap, HashMap, HashSet};

impl EstateCoordinator {
    pub fn query_scoped_lsa(&self, handle: &EstateHandle, query: &str, wing_ids: &[String],
                            filter: &Filter, limit: usize, budget: Option<usize>,
                            expected_generation: Option<&str>)
                            -> Result<SignalReadResult, SignalReadError> {
        if !(1..=256).contains(&limit) { return Err(SignalReadError::InvalidLimit(limit)); }
        if let Some(budget) = budget {
            if !(1..=256).contains(&budget) { return Err(SignalReadError::InvalidBudget(budget)); }
        }
        if query.trim().is_empty() { return Err(SignalReadError::EmptyQuery); }
        if expected_generation.is_some() && wing_ids.len() != 1 {
            return Err(SignalReadError::Underlying("scoped LSA generation mismatch".into()));
        }
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, vectors, _) = corpus.scoped_lsa_resources();
        let index = ScopedLsaIndex::new(storage, vectors);
        let known: HashSet<_> = self.scoped_lsa_wings(handle)?.into_iter().map(|item| item.0).collect();
        let mut selected: Vec<_> = wing_ids.iter().map(|id| id.to_lowercase()).filter(|id| known.contains(id)).collect();
        selected.sort(); selected.dedup();
        let mut rank_score: HashMap<String, f64> = HashMap::new();
        let mut generations = BTreeMap::new();
        let frontier = budget.unwrap_or((limit * 4).clamp(64, 256));
        for wing_id in &selected {
            let cohort = self.scoped_lsa_cohort(handle, wing_id, 10_000_000)?;
            let frame = RecallFrame::new(vec![filter.clone()]);
            let mut allowed = HashSet::new();
            let candidate_ids: Vec<String> = cohort.iter().map(|row| row.id.clone()).collect();
            for batch in candidate_ids.chunks(256) {
                let rows = estate.get_drawers_matching_frame(batch, &frame)
                    .map_err(signal_underlying)?;
                allowed.extend(rows.admissible.into_iter().map(|row| row.id));
            }
            if let Some(read) = index.query_wing_lsa(query, wing_id, frontier, &cohort, Some(&allowed))
                .map_err(SignalReadError::Underlying)? {
                if expected_generation.is_some_and(|expected| expected != read.generation) {
                    return Err(SignalReadError::Underlying("scoped LSA generation mismatch".into()));
                }
                generations.insert(wing_id.clone(), read.generation);
                for (rank, item) in read.matches.iter().enumerate() {
                    *rank_score.entry(item.item_id.clone()).or_default() += 1.0 / (60 + rank + 1) as f64;
                }
            }
        }
        if expected_generation.is_some() && generations.is_empty() {
            return Err(SignalReadError::Underlying("scoped LSA generation mismatch".into()));
        }
        let mut ranked: Vec<_> = rank_score.into_iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut frame = RecallFrame::new(vec![filter.clone()]);
        frame.hydration_level = HydrationLevel::Full;
        let ids: Vec<String> = ranked.iter().map(|row| row.0.clone()).collect();
        let drawers = estate.get_drawers_matching_frame(&ids, &frame)
            .map_err(signal_underlying)?;
        let by_id: HashMap<_, _> = drawers.admissible.into_iter().map(|row| (row.id.clone(), row)).collect();
        let items: Vec<_> = ranked.into_iter().filter_map(|(id, score)| {
            by_id.get(&id).map(|drawer| SignalReadItem {
                id: drawer.id.clone(), room: drawer.parent_node_id.clone(),
                content: drawer.content.clone(), score, container: None, topic: None,
            })
        }).take(limit).collect();
        let scope = if wing_ids.len() == 1 { SignalScope::Wing(wing_ids[0].clone()) } else { SignalScope::Estate };
        let selector = SignalSelector { kind: SignalKind::Dense, model: "lsa".into(), scope: scope.clone() };
        let generation = if wing_ids.len() == 1 { generations.get(&wing_ids[0].to_lowercase()).cloned() } else { None };
        let available = !generations.is_empty();
        Ok(SignalReadResult {
            result_kind: "sources".into(), items: items.clone(),
            read_receipt: SignalReadReceipt {
                requested_signal: selector.clone(), applied_signal: available.then_some(selector),
                resolved_model_id: if wing_ids.len() == 1 { ScopedLsaIndex::model_id(&wing_ids[0]).ok() } else { None },
                representation: available.then(|| "lsa-fp32".into()), generation,
                scope_generations: available.then_some(generations), scope,
                candidate_origin: "selected_signal".into(),
                coverage: SignalReadCoverage { eligible: None, indexed: None, returned: items.len(), complete: Some(false) },
                availability: if available { "available" } else { "missing" }.into(),
                reason: Some(if available { "bounded_candidate_frontier" } else { "no_published_provider" }.into()),
                fallback: "none".into(), elapsed_milliseconds: 0.0, actual_budget: frontier,
            },
        })
    }
}
