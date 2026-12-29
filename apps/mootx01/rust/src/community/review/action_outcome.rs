//! `action_outcome`: the review's one-outcome MCP answer, with an optional
//! reason.

use serde_json::{json, Value};

use super::envelope::envelope;

pub(super) fn action_outcome(outcome: &str, reason: Option<&str>) -> Value {
    match reason {
        Some(reason) => envelope(json!({"outcome": outcome, "reason": reason})),
        None => envelope(json!({"outcome": outcome})),
    }
}

#[cfg(test)] #[path = "action_outcome_tests.rs"] mod tests;
