//! `EstateCoordinator::count_status_kg_facts`: The kg-fact count the estate status reports (every
//! active, accepted fact).

use super::*;

impl EstateCoordinator {
    /// The kg-fact count the estate status reports (every active, accepted
    /// fact). Delegates to `Estate::count_status_kg_facts`.
    pub fn count_status_kg_facts(
        &self,
        handle: &EstateHandle,
    ) -> Result<locus_kit::status_counts::KGFactStatusCounts, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .count_status_kg_facts()
            .map_err(|e| remap("countStatusKGFacts", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
