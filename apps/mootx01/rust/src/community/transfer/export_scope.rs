//! `ExportScope`: one export scope the daemon offers.

use serde_json::{json, Value};

/// A scope token, how many records it would export, and its description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportScope {
    pub scope_token: String,
    pub candidate_count: usize,
    pub description: String,
}

impl ExportScope {
    pub fn to_json(&self) -> Value {
        json!({
            "scopeToken": self.scope_token,
            "candidateCount": self.candidate_count,
            "description": self.description,
        })
    }
}

#[cfg(test)] #[path = "export_scope_tests.rs"] mod tests;
