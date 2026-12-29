use serde::{Deserialize, Serialize};
use substrate_types::hlc::HLC;
use uuid::Uuid;
use super::column_hlc_map::ColumnHLCMap;
use super::packed_hlc::PackedHLC;
use super::sync_event_kind::SyncEventKind;
use super::sync_value_map::SyncValueMap;

/// One sync record, the unit of replication.
/// JSON contract: camelCase field names.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRecord {
    pub table: String,
    pub event: SyncEventKind,
    pub row_key: Uuid,
    pub values: Option<SyncValueMap>,
    pub hlc: PackedHLC,
    pub schema_version: i32,
    /// Serializes as "kitID" (the wire key), not "kitId".
    #[serde(rename = "kitID")]
    pub kit_id: String,
    /// Set to `true` when this record represents a delete tombstone.
    ///
    /// WHY: explicit tombstone flag signals that the deletion HLC must
    /// persist in the `_fed_sync_meta` side table after the row is
    /// hard-deleted (A6 adjudication), preventing stale resurrections.
    /// Serializes as `syncDeleted` (C-8 wire parity).
    ///
    /// Omitted from JSON when None (`skip_serializing_if`); decoded as
    /// None when absent in older wire format (`default`).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub sync_deleted: Option<bool>,

    /// Per-column HLC map for the `fieldLevelLWW` conflict policy (B-8).
    ///
    /// WHY wire-carried: the sender knows which columns were written and at
    /// which HLC. The receiver must not derive column HLCs from the row-grain HLC.
    ///
    /// Nil when `conflict_policy != fieldLevelLWW` or sender does not support
    /// field-level LWW (backward-compat). Omitted from JSON when None (C-8 parity).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub column_hlcs: Option<ColumnHLCMap>,
}

impl SyncRecord {
    pub fn new(
        table: impl Into<String>,
        event: SyncEventKind,
        row_key: Uuid,
        values: Option<SyncValueMap>,
        hlc: HLC,
        schema_version: i32,
        kit_id: impl Into<String>,
    ) -> Self {
        SyncRecord {
            table: table.into(),
            event,
            row_key,
            values,
            hlc: PackedHLC::from(hlc),
            schema_version,
            kit_id: kit_id.into(),
            sync_deleted: None,
            column_hlcs: None,
        }
    }

    /// Construct a tombstone record for a delete event.
    ///
    /// A tombstone carries the delete HLC so the receiver can apply the
    /// same LWW gate as for upserts and persist the HLC in the side table
    /// after hard-deleting the row (A6 adjudication).
    pub fn new_tombstone(
        table: impl Into<String>,
        row_key: Uuid,
        hlc: HLC,
        schema_version: i32,
        kit_id: impl Into<String>,
    ) -> Self {
        SyncRecord {
            table: table.into(),
            event: SyncEventKind::Delete,
            row_key,
            values: None,
            hlc: PackedHLC::from(hlc),
            schema_version,
            kit_id: kit_id.into(),
            sync_deleted: Some(true),
            column_hlcs: None,
        }
    }
}
