use super::VaultReconcileCandidate;

/// Direct, typed reconciliation receipt. It deliberately retains only the
/// values that are authoritative for v2: the drift lists and counts, the
/// candidate review set (both modes), and the import's report when the apply
/// ran the import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultReconcileSnapshot {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
    pub missing: Vec<String>,
    pub import_set_count: u64,
    pub candidate_count: u64,
    pub missing_count: u64,
    pub applied: bool,
    pub candidates: Vec<VaultReconcileCandidate>,
    pub import_report: Option<vault_kit::ImportReport>,
}
