use super::sync_direction::SyncDirection;
use super::sync_error::SyncError;

/// Coarse state for UI bindings.
#[derive(Debug, Clone)]
pub enum SyncState {
    Disabled,
    Enabled {
        zone: String,
        last_push_secs: Option<i64>,
        last_pull_secs: Option<i64>,
    },
    Syncing {
        direction: SyncDirection,
    },
    Errored {
        error: SyncError,
        retry_at_secs: Option<i64>,
    },
}
