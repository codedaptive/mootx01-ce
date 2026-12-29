//! `EstateCoordinator::retire_tunnel`: Retire a tunnel by flipping bit 13 of its
//! `operational_bitmap`.

use super::*;

impl EstateCoordinator {
    /// Retire a tunnel by flipping bit 13 of its `operational_bitmap`.
    ///
    /// Called by OMEGA through the GLK seam (B-1: NeuronKit reaches the substrate
    /// only through GLK verb surface, never directly). Delegates to
    /// `Estate::retire_tunnel(tunnel_id, changed_by, now)`.
    ///
    /// - Returns: `Err(VerbDispatchError::TunnelNotFound)` if no non-tombstoned tunnel
    ///   with `tunnel_id` exists.
    pub fn retire_tunnel(
        &self,
        handle: &EstateHandle,
        tunnel_id: &str,
        changed_by: &str,
        now_epoch_secs: i64,
    ) -> Result<(), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .retire_tunnel(tunnel_id, changed_by, now_epoch_secs)
            .map_err(|e| remap("retireTunnel", tunnel_id, e).into())
    }
}
