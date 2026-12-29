//! `EstateCoordinator::active_tunnels_from`.

use super::*;

impl EstateCoordinator {
    /// Confirmed-active, non-retired, non-tombstoned tunnels whose source
    /// drawer is `drawer_id`, oldest `filed_at` first.
    ///
    /// A handle not in the registry is `EstateNotOpen`; a quiesced or draining
    /// estate is `EstateQuiesced`.
    pub fn active_tunnels_from(
        &self,
        handle: &EstateHandle,
        drawer_id: &str,
    ) -> Result<Vec<locus_kit::tunnel::Tunnel>, VerbDispatchError> {
        if !self.registry.contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        self.estate_for_verb(handle)?
            .active_tunnels_from_sources(&[drawer_id.to_string()])
            .map_err(|e| remap("activeTunnels", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
