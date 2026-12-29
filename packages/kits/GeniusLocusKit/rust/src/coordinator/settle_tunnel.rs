//! `EstateCoordinator::settle_tunnel`: Settle a proposed tunnel.

use super::*;

impl EstateCoordinator {
    /// Settle a proposed tunnel. `accept` selects `Active`; reject selects
    /// `Withdrawn`. LocusKit atomically updates lifecycle and canonical
    /// `reviewedBy`; it intentionally does not persist `reason` or `now` in
    /// tunnel ext, but both are forwarded to retain the current call contract.
    pub fn settle_tunnel(
        &self,
        handle: &EstateHandle,
        tunnel_id: &str,
        accept: bool,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        estate
            .respond_to_tunnel(tunnel_id, accept, changed_by, reason, now)
            .map_err(|e| remap("settleTunnel", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
