//! `EstateCoordinator::write_structural_fingerprint`: Compute one drawer's structural fingerprint
//! and replace its `distillation-features-v1` lane entry.

use super::*;

impl EstateCoordinator {
    // MARK: - write_structural_fingerprint

    /// Compute one drawer's structural fingerprint and replace its
    /// `distillation-features-v1` lane entry. The encode rider and the
    /// hint-seeding path call the free function in `brain::fingerprint_lane`
    /// with the estate's VectorStore directly; this is the handle-addressed
    /// form for the impatient capture path and for callers outside the
    /// crate. Returns true when a lane entry was written (false for empty
    /// content, a zero fingerprint, or an estate with no VectorStore).
    pub fn write_structural_fingerprint(
        &self,
        handle: &EstateHandle,
        drawer_id: &str,
        content: &str,
        now: i64,
    ) -> Result<bool, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        Ok(crate::brain::fingerprint_lane::write_structural_fingerprint(
            self.vector_store_for(handle).as_ref(),
            drawer_id,
            content,
            now,
        ))
    }
}
