//! `EstateCoordinator::active_tunnels_to`: Confirmed-active tunnels whose target drawer is
//! `drawer_id`, oldest `filed_at` first.

use super::*;

impl EstateCoordinator {
    /// Confirmed-active tunnels whose target drawer is `drawer_id`, oldest
    /// `filed_at` first.
    ///
    /// The Rust store has no target-keyed tunnel query, so this filters
    /// `Estate::all_active_tunnels()` (already non-tombstoned and non-retired)
    /// in memory. The tombstone and retired checks are repeated here so the
    /// result does not depend on that store's filter. The sort is stable, so
    /// tunnels filed in the same millisecond keep store order.
    pub fn active_tunnels_to(
        &self,
        handle: &EstateHandle,
        drawer_id: &str,
    ) -> Result<Vec<locus_kit::tunnel::Tunnel>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let mut tunnels: Vec<_> = estate
            .all_active_tunnels()
            .map_err(|e| remap("activeTunnels", &uuid_to_str(&handle.estate_uuid), e))?
            .into_iter()
            .filter(|t| {
                t.target_drawer_id.as_deref() == Some(drawer_id)
                    && t.tombstoned_at.is_none()
                    && !t.is_retired()
                    && t.lifecycle() == locus_kit::tunnel_operational::TunnelLifecycle::Active
            })
            .collect();
        tunnels.sort_by_key(|t| t.filed_at);
        Ok(tunnels)
    }
}
