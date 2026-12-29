// EstateCoordinator::score_units_fact_at: the fact column over every member, at the caller's instant.

use std::collections::HashMap;

use crate::composed_recall_operators::{
    self as ops, ComposedUnit, ScoreAggregate, ScoreSignal, FACT_MATCHES_PER_FACT, FACT_SEED_DEPTH,
};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

use super::ids::member_ids;

impl EstateCoordinator {
    /// The `fact` column: the facts the query matches (`facts_matching_text`,
    /// the first `FACT_SEED_DEPTH`), then the memories that state them
    /// (`memories_for_facts_at`, `FACT_MATCHES_PER_FACT` per fact). A member
    /// that is one of those memories has value 1, any other member 0; the
    /// values are aggregated per unit by `aggregate` (so `Max` is "some member
    /// states a matched fact", `Sum` counts such members, `Mean` is their
    /// share).
    ///
    /// `now` (epoch milliseconds) is the caller's instant, passed to the
    /// fact-to-memory read's drawer recall; the recall only stamps it on trace
    /// rows, and none are written here.
    ///
    /// Errors are the fact reads' own.
    pub fn score_units_fact_at(
        &self,
        handle: &EstateHandle,
        units: &[ComposedUnit],
        query: &str,
        aggregate: ScoreAggregate,
        now: i64,
    ) -> Result<Vec<ComposedUnit>, GeniusLocusKitError> {
        self.estate_for(handle)?;
        let mut scores: HashMap<String, f64> = HashMap::new();
        if !member_ids(units).is_empty() {
            let matched = self.facts_matching_text(handle, query, FACT_SEED_DEPTH)?;
            if !matched.is_empty() {
                let fact_ids: Vec<&str> = matched.iter().map(|m| m.fact_id.as_str()).collect();
                for matches in self.memories_for_facts_at(handle, &fact_ids, FACT_MATCHES_PER_FACT, now)?.values() {
                    for m in matches {
                        scores.insert(m.drawer_id.clone(), 1.0);
                    }
                }
            }
        }
        Ok(ops::score_units(units, ScoreSignal::Fact, &scores, aggregate))
    }
}
