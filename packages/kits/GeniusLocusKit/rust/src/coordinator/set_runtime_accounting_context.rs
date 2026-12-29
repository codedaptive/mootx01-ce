//! `EstateCoordinator::set_runtime_accounting_context`.

use super::*;

impl EstateCoordinator {
    pub fn set_runtime_accounting_context(&mut self, context: Option<corpus_kit_providers::RuntimeModelAccountingContext>) {
        self.runtime_accounting_context = context;
    }
}
