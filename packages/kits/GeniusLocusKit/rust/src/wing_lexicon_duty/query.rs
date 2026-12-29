// EstateCoordinator::query_wing_lexicon: a wing lexicon's neighbour terms, with the read receipt.

use crate::signal_read::{SignalKind, SignalReadCoverage, SignalReadError, SignalReadItem,
    SignalReadReceipt, SignalReadResult, SignalScope, SignalSelector};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;

impl EstateCoordinator {
    pub fn query_wing_lexicon(&self, handle: &EstateHandle, wing_id: &str, term: &str,
                              limit: usize) -> Result<SignalReadResult, SignalReadError> {
        if !(1..=32).contains(&limit) { return Err(SignalReadError::InvalidLimit(limit)); }
        if term.trim().is_empty() { return Err(SignalReadError::EmptyQuery); }
        let corpus = self.corpus_for(handle)
            .ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, _, _) = corpus.scoped_lsa_resources();
        let normalized = wing_id.to_lowercase();
        let model_id = WingLexiconStore::model_id(&normalized)
            .map_err(|e| SignalReadError::Underlying(e.to_string()))?;
        let store = WingLexiconStore::new(storage);
        let cohort = self.wing_lexicon_cohort(handle, &normalized, self.wing_lexicon_budget())?;
        let revision = Self::wing_lexicon_revision(&cohort, &normalized);
        let current = store.is_current(&normalized, &revision)
            .map_err(|e| SignalReadError::Underlying(e.to_string()))?;
        let read = if current { Some(store.neighbours(&normalized, term, limit)
            .map_err(|e| SignalReadError::Underlying(e.to_string()))?) } else { None };
        let items: Vec<_> = read.as_ref().map(|r| r.neighbours.iter().map(|n| SignalReadItem {
            id: n.term_id.clone(), room: normalized.clone(), content: n.term_id.clone(),
            score: n.score(), container: None, topic: None,
        }).collect()).unwrap_or_default();
        let selector = SignalSelector { kind: SignalKind::Lexicon, model: "ppmi".into(),
            scope: SignalScope::Wing(normalized.clone()) };
        let receipt = SignalReadReceipt { requested_signal: selector.clone(),
            applied_signal: read.as_ref().map(|_| selector), resolved_model_id: Some(model_id),
            representation: read.as_ref().map(|_| "ppmi-int16".into()),
            generation: read.as_ref().map(|r| r.generation.clone()), scope_generations: None,
            scope: SignalScope::Wing(normalized), candidate_origin: "selected_signal".into(),
            coverage: SignalReadCoverage { eligible: Some(cohort.len()),
                indexed: read.as_ref().map(|_| cohort.len()), returned: items.len(), complete: Some(read.is_some()) },
            availability: if read.is_some() { "available" } else { "missing" }.into(),
            reason: if read.is_none() { Some("stale_or_unpublished_generation".into()) } else { None },
            fallback: "none".into(), elapsed_milliseconds: 0.0, actual_budget: limit };
        Ok(SignalReadResult { result_kind: "terms".into(), items, read_receipt: receipt })
    }
}
