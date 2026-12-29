// estate_manifest_policy_store/estate_manifest_maintenance_policy_store.rs
//
// `EstateManifestMaintenancePolicyStore`: the struct, its constructor and its
// `MaintenancePolicyStore` impl.

use genius_locus_kit::EstateHandle;

use crate::maintenance_cycle::{
    MaintenanceDaemonState, MaintenancePolicy, MaintenancePolicyStore,
};

use super::keys;
use super::load_value::load_value;
use super::save_value::save_value;
use super::CoordinatorAccess;

/// Manifest-backed `MaintenancePolicyStore`: persists the maintenance policy
/// and the daemon's cycle state to the manifest of the estate `handle`
/// addresses, through GLK `meta` / `set_meta`. Loads return `None` on any
/// failure; saves drop failures.
pub struct EstateManifestMaintenancePolicyStore<C: CoordinatorAccess> {
    coord: C,
    handle: EstateHandle,
}

impl<C: CoordinatorAccess> EstateManifestMaintenancePolicyStore<C> {
    /// Construct a store over `coord` for the estate `handle` addresses.
    pub fn new(coord: C, handle: EstateHandle) -> Self {
        Self { coord, handle }
    }
}

impl<C: CoordinatorAccess> MaintenancePolicyStore for EstateManifestMaintenancePolicyStore<C> {
    fn load_policy(&self) -> Option<MaintenancePolicy> {
        load_value(&self.coord, &self.handle, keys::MAINTENANCE_POLICY)
    }

    fn save_policy(&mut self, policy: MaintenancePolicy) {
        save_value(&self.coord, &self.handle, keys::MAINTENANCE_POLICY, &policy);
    }

    fn load_daemon_state(&self) -> Option<MaintenanceDaemonState> {
        load_value(&self.coord, &self.handle, keys::MAINTENANCE_STATE)
    }

    fn save_daemon_state(&mut self, state: MaintenanceDaemonState) {
        save_value(&self.coord, &self.handle, keys::MAINTENANCE_STATE, &state);
    }
}
