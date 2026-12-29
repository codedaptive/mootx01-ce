// float_nearest.rs: the default slot's nearest outcome, and one producer's
// stored signal read under its captured basis.

use super::*;
use crate::corpus::FloatLaneOutcome;
use synapsekit::engine::metric::FloatMetric;

impl CorpusContentEngine {
    /// Single-signal convenience: the DEFAULT slot's nearest outcome (cosine metric).
    pub fn float_nearest(&self, query: &str, limit: usize) -> FloatLaneOutcome {
        self.float_nearest_per_signal(query, limit, FloatMetric::Cosine)
            .into_iter()
            .next()
            .map(|(_, o)| o)
            .unwrap_or(FloatLaneOutcome::EmptyQuery)
    }

    /// Read one producer and only rows durably covered by its captured basis.
    /// `within` contains canonical IDs admitted by GLK's source-access filter.
    /// Returns (generation, outcome, incomplete_generation); a missing provider
    /// returns None. A basis change during the read fails instead of mislabeling
    /// vectors from another generation.
    pub fn query_stored_signal(
        &self, query: &str, model_id: &str, limit: usize, within: &HashSet<CorpusContentId>,
    ) -> CorpusKitResult<Option<(Option<String>, FloatLaneOutcome, bool)>> {
        let Some(slot) = self.slots.iter().find(|slot| slot.model_id == model_id) else {
            return Ok(None);
        };
        let generation = slot.basis_digest.lock().unwrap().clone();
        let covered = if generation.is_empty() { HashSet::new() } else {
            self.coverage_store.covered_content_ids(model_id, &generation)?
        };
        let admitted: HashSet<_> = within.intersection(&covered).cloned().collect();
        let incomplete_generation = !within.is_subset(&covered);
        let outcome = if admitted.is_empty() {
            if within.is_empty() { FloatLaneOutcome::Hits(vec![]) }
            else { FloatLaneOutcome::UnavailableNoFloatRows }
        } else {
            let mut results = self.float_per_signal(
                query, limit, true, FloatMetric::Cosine, Some(model_id), Some(&admitted), None, None);
            let Some((_, outcome)) = results.pop() else { return Ok(None); };
            outcome
        };
        if *slot.basis_digest.lock().unwrap() != generation {
            return Err(CorpusKitError::StoreUnavailable("stored signal generation changed".into()));
        }
        Ok(Some(((!generation.is_empty()).then_some(generation), outcome, incomplete_generation)))
    }
}
