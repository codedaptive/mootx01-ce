//! `LanPolicy`: the result of `moot_community_lan_policy`.

use serde_json::{json, Value};

/// The live eligibility counts and the policy's description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanPolicy {
    /// Records meeting all three LAN eligibility criteria.
    pub eligible_count: usize,
    /// Records in the ledger failing at least one criterion.
    pub ineligible_count: usize,
    pub policy_description: String,
}

impl LanPolicy {
    pub fn to_json(&self) -> Value {
        json!({
            "eligibleCount": self.eligible_count,
            "ineligibleCount": self.ineligible_count,
            "policyDescription": self.policy_description,
        })
    }
}

#[cfg(test)]
#[path = "lan_policy_tests.rs"]
mod tests;
