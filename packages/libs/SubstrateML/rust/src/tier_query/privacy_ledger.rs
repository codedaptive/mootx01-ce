// tier_query/privacy_ledger.rs
//
// `PrivacyLedger`: Privacy ledger: per-peer cumulative (ε, δ) consumed.

use std::collections::HashMap;

use crate::dp_or_reduce::DPParameters;

/// Privacy ledger: per-peer cumulative (ε, δ) consumed. Reset daily.
#[derive(Debug, Clone)]
pub struct PrivacyLedger {
    /// Cumulative (epsilon, delta) spent per peer (identified by 16-byte
    /// estate ID).
    pub entries: HashMap<[u8; 16], (f64, f64)>,
    pub daily_budget: DPParameters,
}
