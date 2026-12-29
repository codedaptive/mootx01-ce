//! `V2VaultReconcileRequest`: the `moot_vault_reconcile` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2VaultReconcileRequest { pub vault_path: String, pub apply: Option<bool>, pub estate_id: Option<Uuid> }
