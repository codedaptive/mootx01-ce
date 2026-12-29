//! `MetricRow::from_storage_row`: decodes one `metric_samples` storage row.

use persistence_kit::{StorageRow, TypedValue};

use super::decode_tags_json::decode_tags_json;
use super::iso8601_to_epoch::iso8601_to_epoch;
use super::{MetricRow, StatsStoreSchema};

impl MetricRow {
    pub(super) fn from_storage_row(row: StorageRow) -> Option<Self> {
        let row_id = match row.values.get("row_id")? {
            TypedValue::Uuid(u) => *u,
            _ => return None,
        };
        let name = match row.values.get(StatsStoreSchema::NAME_COLUMN)? {
            TypedValue::Text(s) => s.clone(),
            _ => return None,
        };
        let value = match row.values.get(StatsStoreSchema::VALUE_COLUMN)? {
            TypedValue::Float(f) => *f,
            _ => return None,
        };
        let tags_str = match row.values.get(StatsStoreSchema::TAGS_COLUMN)? {
            TypedValue::Text(s) => s.clone(),
            _ => return None,
        };
        // The SQLite backend decodes TEXT ISO-8601 timestamp columns as
        // TypedValue::Timestamp(ms) where the i64 is epoch MILLISECONDS, not seconds.
        // Divide by 1000 to recover epoch seconds (f64) matching the caller's expectation.
        // SQLite errors on invalid timestamp text; the Text arm is defensive.
        let ts_epoch = match row.values.get(StatsStoreSchema::TS_COLUMN)? {
            TypedValue::Timestamp(ms) => *ms as f64 / 1000.0,
            TypedValue::Text(s) => iso8601_to_epoch(s),
            _ => return None,
        };
        let dropbox_id = match row.values.get(StatsStoreSchema::DROPBOX_ID_COLUMN)? {
            TypedValue::Text(s) => s.clone(),
            _ => return None,
        };
        Some(MetricRow {
            row_id,
            name,
            value,
            tags: decode_tags_json(&tags_str),
            ts_epoch,
            dropbox_id,
        })
    }
}
