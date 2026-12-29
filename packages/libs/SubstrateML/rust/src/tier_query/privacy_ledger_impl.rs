// tier_query/privacy_ledger_impl.rs
//
// Inherent impl of `PrivacyLedger`.

use std::collections::HashMap;

use crate::dp_or_reduce::DPParameters;

use super::PrivacyLedger;

impl PrivacyLedger {
    pub fn new(daily_budget: DPParameters) -> Self {
        Self { entries: HashMap::new(), daily_budget }
    }

    pub fn remaining(&self, peer: [u8; 16]) -> (f64, f64) {
        let used = self.entries.get(&peer).copied().unwrap_or((0.0, 0.0));
        (
            (self.daily_budget.epsilon - used.0).max(0.0),
            (self.daily_budget.delta - used.1).max(0.0),
        )
    }

    pub fn can_consume(&self, peer: [u8; 16], query: &DPParameters) -> bool {
        let rem = self.remaining(peer);
        rem.0 >= query.epsilon && rem.1 >= query.delta
    }

    pub fn consume(&mut self, peer: [u8; 16], query: &DPParameters) {
        let used = self.entries.entry(peer).or_insert((0.0, 0.0));
        used.0 += query.epsilon;
        used.1 += query.delta;
    }

    pub fn daily_reset(&mut self) {
        self.entries.clear();
    }
}
