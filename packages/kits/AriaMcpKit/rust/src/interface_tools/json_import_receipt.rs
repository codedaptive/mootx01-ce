//! `JsonImportReceipt`: the typed receipt of a seed JSON import.

/// Source-faithful typed receipt from a seed JSON import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonImportReceipt {
    pub seed_name: String,
    pub drawers_written: usize,
    pub facts_written: usize,
    pub tunnels_created: usize,
    pub enqueued_for_encode: usize,
    pub subjects_provided: i64,
    pub subjects_debt: i64,
    pub seed_sha256: String,
    pub drawer_id_by_record_id: std::collections::BTreeMap<String, String>,
}
