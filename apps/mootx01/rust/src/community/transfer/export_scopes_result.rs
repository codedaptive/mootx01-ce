//! `ExportScopesResult`: the result of `moot_community_transfer_export_scopes`.

use serde_json::{Map, Value};

use super::export_scope::ExportScope;
use crate::community::contract::mcp_envelope;

/// The scopes the daemon offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportScopesResult {
    pub scopes: Vec<ExportScope>,
}

impl ExportScopesResult {
    /// The MCP envelope around `{"scopes": [...]}`.
    pub fn to_json(&self) -> Value {
        let scopes = self.scopes.iter().map(ExportScope::to_json).collect();
        mcp_envelope(Map::from_iter([("scopes".to_owned(), Value::Array(scopes))]))
    }
}

#[cfg(test)] #[path = "export_scopes_result_tests.rs"] mod tests;
