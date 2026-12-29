use super::DatasetColumnSummary;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// JSON payload stored in `Drawer.content` for drawers with
/// `content_kind() == ContentKind::Dataset`.
///
/// `rename_all = "camelCase"` matches the Swift Codable defaults so both
/// legs produce byte-identical JSON field names.
///
/// Reserved fields: `table_signature` and `column_signatures` are in the
/// schema, so they can be populated without a content-field migration. They are
/// `None` until `patch_dataset_handle_signatures_at` sets them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetHandleContent {
    /// UUID of the backing dataset table in the `DatasetStore`.
    /// Used by the erase cascade in `coordinator::expunge` to call
    /// `DatasetStore::drop_dataset(id)` when the handle is erased.
    pub dataset_id: Uuid,

    /// Column schema summary at handle-creation time. Informational —
    /// the authoritative schema lives in the `DatasetStore` itself.
    pub columns: Vec<DatasetColumnSummary>,

    /// Row count at handle-creation time. Informational; may drift as
    /// rows are appended via `DatasetStore::append_rows`.
    pub row_count: i64,

    /// Human-readable description of the dataset's origin (e.g. CSV
    /// filename, API endpoint, tool invocation summary).
    pub source_description: String,

    // --- Reserved signature fields ---

    /// Reserved: dataset-level Merkle signature string.
    /// `None` until `patch_dataset_handle_signatures_at` sets it.
    pub table_signature: Option<String>,

    /// Reserved: per-column content signatures.
    /// Keyed by column name. `None` until `patch_dataset_handle_signatures_at` sets it.
    pub column_signatures: Option<std::collections::HashMap<String, String>>,
}
