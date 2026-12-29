//! `EventRow::from_storage_row`: decodes one `event_samples` storage row.

use persistence_kit::{StorageRow, TypedValue};

use super::iso8601_to_epoch::iso8601_to_epoch;
use super::{EventRow, StatsStoreSchema};

impl EventRow {
    pub(super) fn from_storage_row(row: StorageRow) -> Option<Self> {
        let row_id = match row.values.get("row_id")? {
            TypedValue::Uuid(u) => *u,
            _ => return None,
        };
        let kind = match row.values.get(StatsStoreSchema::KIND_COLUMN)? {
            TypedValue::Text(s) => s.clone(),
            _ => return None,
        };
        let noun_type = match row.values.get(StatsStoreSchema::NOUN_TYPE_COLUMN)? {
            TypedValue::Int(i) => *i,
            _ => return None,
        };
        let estate_row_id = match row.values.get(StatsStoreSchema::ROW_ID_COLUMN)? {
            TypedValue::Text(s) => s.clone(),
            _ => return None,
        };
        let estate = match row.values.get(StatsStoreSchema::ESTATE_COLUMN)? {
            TypedValue::Text(s) => s.clone(),
            _ => return None,
        };
        // Timestamp is stored as TEXT ISO-8601; the SQLite backend decodes it as
        // TypedValue::Timestamp(ms) — epoch MILLISECONDS. Divide by 1000 → seconds.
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
        Some(EventRow {
            row_id,
            kind,
            noun_type,
            estate_row_id,
            estate,
            ts_epoch,
            dropbox_id,
        })
    }
}
