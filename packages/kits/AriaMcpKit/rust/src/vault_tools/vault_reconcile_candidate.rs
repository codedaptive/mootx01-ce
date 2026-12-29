/// One candidate surfaced by a vault reconciliation dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultReconcileCandidate {
    pub stable_source_key: String,
    pub vault_path: String,
    pub sha256: String,
}
