//! `V2VaultExportResult`: the receipt of a vault export.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultExportResult { pub job_id: Uuid, pub vault: String, pub scope: String, pub datasets_exported: Option<u64>, pub warnings: Option<Vec<String>> }
