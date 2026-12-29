//! `V2VaultExportRequest`: the `moot_vault_export` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2VaultExportRequest { pub vault_path: String, pub scope: Option<String>, pub estate_id: Option<Uuid> }
