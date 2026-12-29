//! `EstateCoordinator::set_migration_fault_token`.

use super::*;

impl EstateCoordinator {
    #[doc(hidden)]
    pub fn set_migration_fault_token(&mut self, token: Option<String>) {
        self.migration_fault_token = token;
    }
}
