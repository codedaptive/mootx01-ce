//! `EstateCoordinator::active_tunnels_touching`: Active tunnels of any kind in `kinds` touching any
//! drawer in `drawer_ids` on the side `direction` names, in `filed_at` then id order, in one
//! batched read; lifecycle, retirement and tombstone filters run in the store.

use super::*;

impl EstateCoordinator {
    /// Active tunnels of any kind in `kinds` touching any drawer in
    /// `drawer_ids` on the side `direction` names, in `filed_at` then id
    /// order, in one batched read; lifecycle, retirement and tombstone
    /// filters run in the store. Delegates to
    /// `Estate::active_tunnels_touching`.
    pub fn active_tunnels_touching(
        &self,
        handle: &EstateHandle,
        kinds: &[locus_kit::tunnel_operational::TunnelKind],
        drawer_ids: &[String],
        direction: locus_kit::tunnel::TunnelReadDirection,
    ) -> Result<Vec<locus_kit::tunnel::Tunnel>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .active_tunnels_touching(kinds, drawer_ids, direction)
            .map_err(|e| remap("activeTunnels", "", e).into())
    }
}
