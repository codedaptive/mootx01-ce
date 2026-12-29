//! `RegistryFlipWindow`: one open `publish_shadow_generation` flip.

use super::*;

mod registry_flip_window_drop;

/// One open `publish_shadow_generation` flip, counted in
/// `HotState::registry_flips_open` for as long as the value lives.
///
/// Opening raises the counter and bumps the epoch; dropping lowers it and
/// bumps the epoch again. Closing on drop rather than by hand means a panic
/// inside the flip's transaction block still closes the window as the stack
/// unwinds; a counter left raised would stop every registry cache, float
/// index and HNSW graph from being cached again for the life of the store.
pub(super) struct RegistryFlipWindow<'a> {
    state: &'a Mutex<HotState>,
}

impl<'a> RegistryFlipWindow<'a> {
    pub(super) fn open(state: &'a Mutex<HotState>) -> Result<Self, SynapseKitError> {
        let mut hot = state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        hot.registry_flips_open += 1;
        hot.registry_flip_epoch = hot.registry_flip_epoch.wrapping_add(1);
        Ok(Self { state })
    }
}
