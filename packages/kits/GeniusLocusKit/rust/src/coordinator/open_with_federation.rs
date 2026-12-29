//! `EstateCoordinator::open_with_federation`: Admit an estate into the registry.

use super::*;

impl EstateCoordinator {
    /// Admit an estate into the registry. Opens the underlying
    /// `locus_kit::Estate` over `store`, derives the handle's UUID from the opened
    /// estate, and registers it under a fresh `EstateHandle` carrying the
    /// zoom window.
    ///
    /// `federate` is the caller's explicit per-open choice: whether this open
    /// establishes the estate's Ed25519 federation identity. A registered
    /// estate, the one this machine owns, federates; a transient estate never
    /// mints an identity. Off by default because minting is additive cost.
    ///
    /// Refuses a UUID already registered (spec § 7.7: estate UUIDs are
    /// immutable, so a duplicate is almost certainly the same store opened
    /// twice).
    pub fn open_with_federation(
        &mut self,
        store: Arc<dyn DrawerStore>,
        owner: OwnerCredentials,
        zoom_window_low: i64,
        zoom_window_high: i64,
        federate: bool,
    ) -> Result<EstateHandle, GeniusLocusKitError> {
        self.open_with_policy(store, owner, zoom_window_low, zoom_window_high, federate, false)
    }
}
