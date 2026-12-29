//! `V2VaultImportResult`: the receipt of a vault import.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultImportResult { pub job_id: Uuid, pub vault: String, pub note_count: u64, pub status: String, pub drawers_written: Option<u64>, pub drawers_updated: Option<u64>, pub items_skipped: Option<u64>, pub tunnels_created: Option<u64>, pub fdc_classified: Option<u64>, pub fdc_unclassified: Option<u64>, pub datasets_imported: Option<u64>, pub warnings: Option<Vec<String>> }
