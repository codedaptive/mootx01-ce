//! What the swap did, for exact reporting.

use crate::SiblingOutcome;
use std::path::PathBuf;

/// What the swap did, for exact reporting. `untrashed_original_path` is set
/// when the plaintext original could NOT be moved to the Trash and is still
/// sitting beside the estate — the caller MUST surface it. `siblings` has one
/// entry per sidelined `-wal`/`-shm` file that was moved, in move order, each
/// classified like the original; it is empty when no sibling was beside the
/// original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapOutcome {
    pub daemon_was_running: bool,
    pub daemon_restarted: bool,
    pub trashed_original_url: Option<PathBuf>,
    pub untrashed_original_path: Option<String>,
    pub siblings: Vec<SiblingOutcome>,
}
