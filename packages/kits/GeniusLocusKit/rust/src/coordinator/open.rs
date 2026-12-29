//! `EstateCoordinator::open`: Admit an estate into the registry without federation.

use super::*;

impl EstateCoordinator {
    /// Admit an estate into the registry without federation. See
    /// `open_with_federation`.
    pub fn open(
        &mut self,
        store: Arc<dyn DrawerStore>,
        owner: OwnerCredentials,
        zoom_window_low: i64,
        zoom_window_high: i64,
    ) -> Result<EstateHandle, GeniusLocusKitError> {
        self.open_with_federation(store, owner, zoom_window_low, zoom_window_high, false)
    }
}
