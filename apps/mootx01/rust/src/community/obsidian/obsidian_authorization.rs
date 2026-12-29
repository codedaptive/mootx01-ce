//! `ObsidianAuthorization`: the result of `moot_community_obsidian_authorization`.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// The vault authorization, discriminated by `state` on the wire (Swift
/// `ObsidianAuthorization`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsidianAuthorization {
    /// No vault is selected for this estate.
    Missing,
    /// A vault is selected and its authorization is current.
    Valid { vault_url: String, display_name: String },
    /// A vault was selected, but its access was revoked or expired.
    NeedsRenewal { vault_url: String, display_name: String, reason: String },
}

impl ObsidianAuthorization {
    /// The MCP envelope around the authorization.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Missing => Map::from_iter([("state".to_owned(), json!("missing"))]),
            Self::Valid { vault_url, display_name } => Map::from_iter([
                ("state".to_owned(), json!("valid")),
                ("vaultURL".to_owned(), json!(vault_url)),
                ("displayName".to_owned(), json!(display_name)),
            ]),
            Self::NeedsRenewal { vault_url, display_name, reason } => Map::from_iter([
                ("state".to_owned(), json!("needsRenewal")),
                ("vaultURL".to_owned(), json!(vault_url)),
                ("displayName".to_owned(), json!(display_name)),
                ("reason".to_owned(), json!(reason)),
            ]),
        })
    }
}

#[cfg(test)] #[path = "obsidian_authorization_tests.rs"] mod tests;
