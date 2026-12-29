//! `EstateCoordinator::migration_fault_token`.

use super::*;

impl EstateCoordinator {
    #[doc(hidden)]
    pub fn migration_fault_token(&self) -> Option<&str> {
        self.migration_fault_token.as_deref()
    }
}
