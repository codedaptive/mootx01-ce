//! `EstateCoordinator::open_with_policy`: Frozen opens retain current pruning aggregates in memory
//! only.

use super::*;

impl EstateCoordinator {
    /// Frozen opens retain current pruning aggregates in memory only.
    ///
    /// This is the coordinator's one translation of a boolean `federate` into
    /// LocusKit's `IdentityPosture`; `open` and `open_with_federation` reach it
    /// through here. `true` becomes `IdentityPosture::Federating` carrying the
    /// folder set by `with_identity_folder` (`None` if it was never called);
    /// `false` becomes `IdentityPosture::Off`, which never reads, writes, or
    /// deletes an identity key. LocusKit picks a federating open's custody by
    /// backend: an in-memory backend gets a fresh in-memory key store and
    /// ignores the folder, while every other backend, including a store with no
    /// `storage()`, needs the folder; without it the open fails at run time
    /// with `GeniusLocusKitError::IdentityFolderRequired`. A frozen open skips
    /// identity custody whatever `federate` says.
    ///
    /// `provision` does not use this translation: it picks its posture from
    /// `EstateLifetime`, and an ephemeral provision keeps its identity key in
    /// memory even over SQLite, which `federate` cannot express.
    ///
    /// The first admission in a process also starts lattice_lib's one-time
    /// FDC classifier load without waiting for it; `first_capture_warmup`
    /// explains why it runs on its own thread.
    pub fn open_with_policy(
        &mut self, store: Arc<dyn DrawerStore>, owner: OwnerCredentials,
        zoom_window_low: i64, zoom_window_high: i64, federate: bool, frozen: bool,
    ) -> Result<EstateHandle, GeniusLocusKitError> {
        let posture = if federate {
            IdentityPosture::Federating { identity_folder: self.identity_folder.clone() }
        } else {
            IdentityPosture::Off
        };
        self.open_with_identity_posture(store, owner, zoom_window_low, zoom_window_high, posture, frozen)
    }
}
