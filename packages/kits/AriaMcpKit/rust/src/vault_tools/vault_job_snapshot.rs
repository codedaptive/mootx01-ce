use super::{VaultJobKind, VaultJobResult};

/// Typed terminal snapshot for a locally minted vault job.  The synchronous
/// Rust backend records jobs only after work completes, so this never claims a
/// running state that did not occur.
#[derive(Debug, Clone)]
pub struct VaultJobSnapshot {
    pub job_id: uuid::Uuid,
    pub kind: VaultJobKind,
    pub vault_path: String,
    pub result: VaultJobResult,
    /// Milliseconds from the job's start to this snapshot, on the ledger's
    /// clock; 0 when the clock reads below the start.
    pub elapsed_millis: u64,
}
