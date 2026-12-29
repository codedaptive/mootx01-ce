//! `V2VaultImportRequest`: the `moot_vault_import` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2VaultImportRequest { pub vault_path: String, pub mode: Option<String>, pub estate_id: Option<Uuid> }
