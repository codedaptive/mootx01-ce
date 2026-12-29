use std::collections::VecDeque;
use std::sync::Mutex;
use super::vault_job_entry::VaultJobEntry;
use super::VaultJobClock;

// ---------------------------------------------------------------------------
// Vault job ledger — synchronous parity for moot_vault_job
// Tool-surface parity is kept even though the backend is synchronous: Rust
// vault ops complete before returning, so the ledger records the completed
// result immediately. moot_vault_job(id) looks it up.
// ---------------------------------------------------------------------------

/// Bounded in-process ledger of completed vault jobs.
///
/// Bounded to `MAX_JOBS` entries (insertion order, oldest evicted first) to
/// prevent unbounded memory growth in long-running servers. Wrapped in
/// `Mutex` so `Dispatcher` can hold it as a shared field accessible via `&self`.
/// Each entry keeps its job's start time, so a snapshot's elapsed time is
/// measured at the poll and keeps growing after the job completes.
pub struct VaultJobLedger {
    pub(super) jobs: Mutex<VecDeque<VaultJobEntry>>,
    pub(super) clock: VaultJobClock,
}
