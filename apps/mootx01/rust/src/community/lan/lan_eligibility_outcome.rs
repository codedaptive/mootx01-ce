//! `LanEligibilityOutcome`: the result of
//! `moot_community_lan_refresh_eligibility`.

use serde_json::{json, Value};

/// A refresh's outcome, discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanEligibilityOutcome {
    /// The counts recomputed from the capture ledger.
    Updated { eligible_count: usize, ineligible_count: usize },
    /// The policy forbids a refresh.
    Refused { reason: String },
    /// An unexpected error while recomputing eligibility.
    Failed { reason: String },
}

impl LanEligibilityOutcome {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Updated { eligible_count, ineligible_count } => json!({
                "outcome": "updated",
                "eligibleCount": eligible_count,
                "ineligibleCount": ineligible_count,
            }),
            Self::Refused { reason } => json!({"outcome": "refused", "reason": reason}),
            Self::Failed { reason } => json!({"outcome": "failed", "reason": reason}),
        }
    }
}

#[cfg(test)]
#[path = "lan_eligibility_outcome_tests.rs"]
mod tests;
