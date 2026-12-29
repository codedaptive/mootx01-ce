//! `TransferPlan`: a read-only plan of an import or an export.

use serde_json::{json, Value};

use super::transfer_format::TransferFormat;

/// What an execute of this plan would do. The contract's invariant:
/// `estimated_transfer_count + policy_exclusion_count <= candidate_count`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferPlan {
    pub format: TransferFormat,
    pub candidate_count: usize,
    pub conflict_count: usize,
    pub invalid_count: usize,
    pub policy_exclusion_count: usize,
    pub estimated_transfer_count: usize,
    pub execution_permitted: bool,
    /// `"<uuid>:<fingerprint>"`: the plan's key, and the estate fingerprint at
    /// plan time that execute checks for staleness.
    pub plan_token: String,
}

impl TransferPlan {
    pub fn to_json(&self) -> Value {
        json!({
            "format": self.format.to_json(),
            "candidateCount": self.candidate_count,
            "conflictCount": self.conflict_count,
            "invalidCount": self.invalid_count,
            "policyExclusionCount": self.policy_exclusion_count,
            "estimatedTransferCount": self.estimated_transfer_count,
            "executionPermitted": self.execution_permitted,
            "planToken": self.plan_token,
        })
    }
}

#[cfg(test)] #[path = "transfer_plan_tests.rs"] mod tests;
