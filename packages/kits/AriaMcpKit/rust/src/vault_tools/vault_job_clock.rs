use std::sync::Arc;

/// Milliseconds on a monotonic clock. The ledger reads it when a job starts
/// and at each poll; elapsed time is the difference.
pub type VaultJobClock = Arc<dyn Fn() -> u64 + Send + Sync>;
