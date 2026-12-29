//! `PersistedSyncState`: the sync state sidecar, `obsidian-state.json`.

use serde::{Deserialize, Serialize};

/// Swift's Codable `PersistedSyncState`, key for key, so either port reads the
/// other's file. `enabled` stays a JSON boolean: it is Swift's wire key. Each
/// `None` field is left out, as Swift's encoder does. The default is the state
/// of a daemon that never enabled the sync: disabled, with no checkpoint and
/// no interruption.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PersistedSyncState {
    /// ISO 8601 time of the last checkpoint after a startup resync.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) checkpoint_at: Option<String>,
    pub(super) enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) interrupted_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) interrupted_retryable: Option<bool>,
    /// The vault's note count at the last checkpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) record_count: Option<i64>,
}

#[cfg(test)] #[path = "persisted_sync_state_tests.rs"] mod tests;
