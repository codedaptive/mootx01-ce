// maintenance_cycle/maintenance_policy_store_for_in_memory_maintenance_policy_store.rs
//
// `MaintenancePolicyStore` for `InMemoryMaintenancePolicyStore`.

use super::{MaintenancePolicy, MaintenancePolicyStore, InMemoryMaintenancePolicyStore};

impl MaintenancePolicyStore for InMemoryMaintenancePolicyStore {
    fn load_policy(&self) -> Option<MaintenancePolicy> {
        self.stored
    }

    fn save_policy(&mut self, policy: MaintenancePolicy) {
        self.stored = Some(policy);
    }
}
