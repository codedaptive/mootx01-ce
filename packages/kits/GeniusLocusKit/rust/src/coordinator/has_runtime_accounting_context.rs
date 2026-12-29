//! `EstateCoordinator::has_runtime_accounting_context`: Whether encoder programs built from here on
//! are charged to a process admission ledger (`set_runtime_accounting_context`).

use super::*;

impl EstateCoordinator {
    /// Whether encoder programs built from here on are charged to a process
    /// admission ledger (`set_runtime_accounting_context`).
    pub fn has_runtime_accounting_context(&self) -> bool {
        self.runtime_accounting_context.is_some()
    }
}
