//! `EstateCoordinator::recall_kg_facts`: Recall kg-fact rows for the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    /// Recall kg-fact rows for the estate addressed by `handle`.
    ///
    /// Returns the kg-facts whose typed state is in declared Cluster A —
    /// active, pending, contested or accepted —
    /// ordered by `filed_at` ascending. Delegates to
    /// `Estate::all_kg_facts`, the estate-wide active read path. Holds a
    /// ticket from the coordinator's foreground gate for the whole call; for
    /// client calls. Background work calls `recall_kg_facts_background`.
    pub fn recall_kg_facts(
        &self,
        handle: &EstateHandle,
    ) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError> {
        let _ticket = self.foreground_gate.enter();
        self.recall_kg_facts_background(handle)
    }
}
