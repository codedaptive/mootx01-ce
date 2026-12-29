// newest_submitted_at: the greatest submit HLC among one stream's "new" and "cur" rows.

use persistence_kit::{StoragePredicate, TypedValue};

use crate::error::QueueError;
use crate::job::{hlc_key, StreamId, HLC};

use super::{storage_err, PersistenceKitBackend, QUEUE_KIT_TABLE_NAME};

pub(super) fn newest_submitted_at(
    backend: &PersistenceKitBackend,
    stream: &StreamId,
) -> Result<Option<HLC>, QueueError> {
    let col = PersistenceKitBackend::col;
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::In(
            col("status"),
            vec![TypedValue::Text("new".to_string()), TypedValue::Text("cur".to_string())],
        ),
        StoragePredicate::Eq(col("stream_id"), TypedValue::Text(stream.0.clone())),
    ]);
    let rows = backend.storage.row_store()
        .query(QUEUE_KIT_TABLE_NAME, Some(&predicate), &[], None, None)
        .map_err(storage_err)?;
    Ok(rows
        .iter()
        .filter_map(|r| PersistenceKitBackend::decode_row(r).ok())
        .map(|j| j.submitted_at)
        .max_by_key(hlc_key))
}
