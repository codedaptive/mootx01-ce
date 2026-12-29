//! `VaultSelectionOutcome`: the result of `moot_community_obsidian_select_vault`.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// A vault selection's outcome, discriminated by `outcome` on the wire (Swift
/// `VaultSelectionOutcome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultSelectionOutcome {
    /// The bookmark names an accessible directory, now the estate's vault.
    Selected { vault_url: String, display_name: String },
    /// The bookmark names no accessible directory.
    Denied { reason: String },
}

impl VaultSelectionOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Selected { vault_url, display_name } => Map::from_iter([
                ("outcome".to_owned(), json!("selected")),
                ("vaultURL".to_owned(), json!(vault_url)),
                ("displayName".to_owned(), json!(display_name)),
            ]),
            Self::Denied { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("denied")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "vault_selection_outcome_tests.rs"] mod tests;
