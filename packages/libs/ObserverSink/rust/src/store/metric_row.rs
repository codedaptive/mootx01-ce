//! `MetricRow`: a decoded `metric_samples` row. Its decoder is in `metric_row_impl.rs`.

use std::collections::BTreeMap;

use uuid::Uuid;

/// A decoded metric sample row from the `metric_samples` table.
pub struct MetricRow {
    pub row_id: Uuid,
    pub name: String,
    pub value: f64,
    /// Decoded tag map (BTreeMap for deterministic ordering in tests).
    pub tags: BTreeMap<String, String>,
    /// Timestamp as epoch seconds (decoded from ISO-8601 TEXT).
    pub ts_epoch: f64,
    pub dropbox_id: String,
}
