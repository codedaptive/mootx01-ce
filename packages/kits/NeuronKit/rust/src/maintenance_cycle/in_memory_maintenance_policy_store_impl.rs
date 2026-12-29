// maintenance_cycle/in_memory_maintenance_policy_store_impl.rs
//
// Inherent impl of `InMemoryMaintenancePolicyStore`.

use super::{MaintenancePolicy, InMemoryMaintenancePolicyStore};

impl InMemoryMaintenancePolicyStore {
    /// Create an empty store, or seed it with an initial policy.
    pub fn new(initial: Option<MaintenancePolicy>) -> Self {
        Self { stored: initial }
    }
}
