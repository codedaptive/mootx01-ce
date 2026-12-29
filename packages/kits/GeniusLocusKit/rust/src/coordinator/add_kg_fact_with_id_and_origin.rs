//! `EstateCoordinator::add_kg_fact_with_id_and_origin`: File a KGFact under a caller-supplied id.

use super::*;

impl EstateCoordinator {
    /// File a KGFact under a caller-supplied id.
    ///
    /// Callers that derive a deterministic id — the meeting-decision seam
    /// derives one from source drawer + subject + predicate + object so a
    /// re-run recognises what it already filed — need to name the row rather
    /// than take a fresh UUID.
    #[allow(clippy::too_many_arguments)]
    pub fn add_kg_fact_with_id_and_origin(
        &self,
        handle: &EstateHandle,
        id: &str,
        subject: &str,
        predicate: &str,
        object: &str,
        source_drawer_id: &str,
        origin: &locus_kit::kg_fact::KGFactOrigin,
        now: i64,
    ) -> Result<locus_kit::kg_fact::KGFact, VerbDispatchError> {
        self.add_kg_fact_with_id_origin_and_extraction(
            handle,
            id,
            subject,
            predicate,
            object,
            source_drawer_id,
            origin,
            &locus_kit::kg_fact::KGFactExtractionMetadata::default(),
            now,
        )
    }
}
