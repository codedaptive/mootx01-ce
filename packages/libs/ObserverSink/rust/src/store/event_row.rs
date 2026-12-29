//! `EventRow`: a decoded `event_samples` row. Its decoder is in `event_row_impl.rs`.

use uuid::Uuid;

/// A decoded event sample row from the `event_samples` table.
pub struct EventRow {
    pub row_id: Uuid,
    pub kind: String,
    pub noun_type: i64,
    pub estate_row_id: String,
    pub estate: String,
    pub ts_epoch: f64,
    pub dropbox_id: String,
}
