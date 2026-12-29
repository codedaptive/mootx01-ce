//! `EstateCoordinator::recall_kg_fact_timeline`: Recall ALL kg-fact rows for the estate — active
//! and retired — in chronological order (`filed_at` ascending), suitable for powering the
//! `moot_fact_timeline` tool.

use super::*;

impl EstateCoordinator {
    // MARK: - recall_kg_fact_timeline

    /// Recall ALL kg-fact rows for the estate — active and retired — in
    /// chronological order (`filed_at` ascending), suitable for powering
    /// the `moot_fact_timeline` tool.
    ///
    /// Unlike `recall_kg_facts`, which admits only declared Cluster-A states,
    /// this method reads every row ever filed, including
    /// facts in `withdrawn`, `expired`, `decayed`, `superseded`, `rejected`,
    /// and `tombstoned` states.  The full lifecycle history lets callers trace
    /// how structured knowledge in the estate evolved over time.
    ///
    /// Optional `entity` filter: when `Some`, only facts whose `subject` or
    /// `object` contains the given string are returned, case-insensitively.
    ///
    /// Delegates to `Estate::all_kg_facts_including_retired`.
    pub fn recall_kg_fact_timeline(
        &self,
        handle: &EstateHandle,
        entity: Option<&str>,
    ) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let mut facts = estate
            .all_kg_facts_including_retired()
            .map_err(|e| VerbDispatchError::from(remap("recallKGFactTimeline", "", e)))?;
        // Case-insensitive substring match on subject OR object: the needle and the
        // subject/object are both lowercased, so a capitalised name still matches.
        if let Some(e) = entity {
            let needle = e.to_lowercase();
            facts.retain(|f| {
                f.subject.to_lowercase().contains(&needle)
                    || f.object.to_lowercase().contains(&needle)
            });
        }
        Ok(facts)
    }
}
