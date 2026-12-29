use super::{VaultJobKind, VaultJobResult};

/// One completed vault job record stored in the ledger.
///
/// The Rust backend completes synchronously, so there is no "running" state:
/// records are written to the ledger only on completion. The ledger keeps the
/// job's start time beside the record, and `moot_vault_job` reports the time
/// from that start to the poll.
#[derive(Debug, Clone)]
pub struct VaultJobRecord {
    pub job_id: String,
    pub kind: VaultJobKind,
    pub vault_path: String,
    pub result: VaultJobResult,
}
