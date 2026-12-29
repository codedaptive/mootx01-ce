/// Result summary for one push or pull cycle.
///
/// For Federation, `pushed` counts the unique outbox entries accepted by at least
/// one peer, and is zero when none accepts. An entry is counted once however many
/// peers accept it; the count is never multiplied by peers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncReceipt {
    pub pushed: usize,
    pub pulled: usize,
    pub conflicts: usize,
    /// Unix epoch seconds at completion.
    pub timestamp_secs: i64,
}

impl SyncReceipt {
    pub const fn empty() -> Self {
        SyncReceipt {
            pushed: 0,
            pulled: 0,
            conflicts: 0,
            timestamp_secs: 0,
        }
    }

    pub fn now(pushed: usize, pulled: usize, conflicts: usize) -> Self {
        SyncReceipt {
            pushed,
            pulled,
            conflicts,
            timestamp_secs: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0),
        }
    }
}
