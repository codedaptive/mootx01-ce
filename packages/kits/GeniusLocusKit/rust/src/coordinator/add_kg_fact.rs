//! `EstateCoordinator::add_kg_fact`: Capture a new KGFact in the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - add_kg_fact

    /// Capture a new KGFact in the estate addressed by `handle`.
    ///
    /// Allocates a UUID v4 id, constructs a `KGFact` with all-zero bitmaps,
    /// and delegates to `Estate::add_kg_fact`. Returns the stored fact so
    /// callers can retain the generated id.
    ///
    /// `now` is epoch milliseconds. Always pass the current time from
    /// the caller; never call time inside this method — keeps the coordinator deterministic.
    pub fn add_kg_fact(
        &self,
        handle: &EstateHandle,
        subject: &str,
        predicate: &str,
        object: &str,
        source_drawer_id: &str,
        now: i64,
    ) -> Result<locus_kit::kg_fact::KGFact, VerbDispatchError> {
        self.add_kg_fact_with_origin(
            handle,
            subject,
            predicate,
            object,
            source_drawer_id,
            &locus_kit::kg_fact::KGFactOrigin::default(),
            now,
        )
    }
}
