//! `EstateCoordinator::add_kg_fact_with_origin`: File a KGFact that records where it came from —
//! the filing host, or the foreign palace key and record id of an imported triple.

use super::*;

impl EstateCoordinator {
    /// File a KGFact that records where it came from — the filing host, or
    /// the foreign palace key and record id of an imported triple.
    ///
    /// Rust has no default arguments, so `add_kg_fact` is the empty-origin
    /// entry point and delegates here.
    ///
    /// `source_drawer_id` is a **local** drawer id or `""` — a foreign
    /// palace key belongs in `origin.foreign_source_key`, never here.
    pub fn add_kg_fact_with_origin(
        &self,
        handle: &EstateHandle,
        subject: &str,
        predicate: &str,
        object: &str,
        source_drawer_id: &str,
        origin: &locus_kit::kg_fact::KGFactOrigin,
        now: i64,
    ) -> Result<locus_kit::kg_fact::KGFact, VerbDispatchError> {
        self.add_kg_fact_with_id_and_origin(
            handle,
            &Uuid::new_v4().to_string(),
            subject,
            predicate,
            object,
            source_drawer_id,
            origin,
            now,
        )
    }
}
