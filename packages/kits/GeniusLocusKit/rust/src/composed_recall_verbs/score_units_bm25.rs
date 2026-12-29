// EstateCoordinator::score_units_bm25: the bm25 column over every member.

use std::collections::{HashMap, HashSet};

use crate::composed_recall_operators::{self as ops, ComposedUnit, ScoreAggregate, ScoreSignal};
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

use super::bm25_failure;
use super::ids::member_ids;

impl EstateCoordinator {
    /// The `bm25` column: one CorpusKit BM25 read
    /// (`bm25_top_k_by_source_within`) scoped to every member id, limit the
    /// member count, so every member the query's terms reach is scored; a
    /// member absent from the result scores 0. Member values are aggregated
    /// per unit by `aggregate` (`composed_recall_operators::score_units`).
    /// `None` when the estate has no corpus registered: the column is absent.
    /// An empty query scores every member 0. A failed CorpusKit BM25 read
    /// returns `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)`
    /// with verb `scoreUnitsBM25` and the CorpusKit error in its reason.
    pub fn score_units_bm25(
        &self,
        handle: &EstateHandle,
        units: &[ComposedUnit],
        query: &str,
        aggregate: ScoreAggregate,
    ) -> Result<Option<Vec<ComposedUnit>>, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        let Some(corpus) = self.corpus_kits.get(handle) else { return Ok(None) };
        let ids = member_ids(units);
        let mut scores: HashMap<String, f64> = HashMap::new();
        if !ids.is_empty() && !query.is_empty() {
            let within: HashSet<String> = ids.iter().cloned().collect();
            for (id, score) in corpus
                .bm25_top_k_by_source_within(query, ids.len(), &within)
                .map_err(|e| bm25_failure("scoreUnitsBM25", e))?
            {
                scores.insert(id, f64::from(score));
            }
        }
        Ok(Some(ops::score_units(units, ScoreSignal::Bm25, &scores, aggregate)))
    }
}
