use serde::{Deserialize, Serialize};

/// Direction of replication per synced table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SyncDirection {
    Bidirectional,
    PushOnly,
    PullOnly,
}
