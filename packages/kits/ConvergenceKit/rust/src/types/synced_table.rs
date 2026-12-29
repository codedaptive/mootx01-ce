use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use super::conflict_policy::ConflictPolicy;
use super::sync_direction::SyncDirection;

/// Declaration of a single synced table within a manifest.
/// JSON contract: camelCase field names.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncedTable {
    pub name: String,
    #[serde(default = "default_direction")]
    pub direction: SyncDirection,
    pub primary_key_column: String,
    #[serde(default = "default_conflict_policy")]
    pub conflict_policy: ConflictPolicy,
    /// Explicit immutable-content privacy retraction; default preserves audit tables.
    #[serde(default, skip_serializing_if = "is_false")]
    pub allows_tombstones: bool,
    /// Columns excluded from sync. Locally recomputed on every device.
    /// Exclusion semantics only — not inclusion. JSON key "excludedColumns"; omitted when
    /// empty for backward compat (serde default = empty set).
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pub excluded_columns: HashSet<String>,
}

fn is_false(value: &bool) -> bool { !*value }

fn default_direction() -> SyncDirection {
    SyncDirection::Bidirectional
}

fn default_conflict_policy() -> ConflictPolicy {
    ConflictPolicy::LastWriterWinsByHLC
}

impl SyncedTable {
    pub fn new(name: impl Into<String>, primary_key_column: impl Into<String>) -> Self {
        SyncedTable {
            name: name.into(),
            direction: SyncDirection::Bidirectional,
            primary_key_column: primary_key_column.into(),
            conflict_policy: ConflictPolicy::LastWriterWinsByHLC,
            excluded_columns: HashSet::new(),
            allows_tombstones: false,
        }
    }

    pub fn with_tombstones(mut self) -> Self {
        self.allows_tombstones = true;
        self
    }

    pub fn with_direction(mut self, direction: SyncDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_conflict_policy(mut self, policy: ConflictPolicy) -> Self {
        self.conflict_policy = policy;
        self
    }

    /// Builder: set columns to exclude from sync. Locally recomputed on every device.
    pub fn with_excluded_columns(mut self, columns: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.excluded_columns = columns.into_iter().map(Into::into).collect();
        self
    }
}
