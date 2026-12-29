use persistence_kit::predicate::OrderClause;
use persistence_kit::{StoragePredicate, TypedValue};

use super::{storage_err, PersistenceKitBackend, QUEUE_KIT_TABLE_NAME};
use crate::error::QueueError;
use crate::job::{Job, StreamId};

impl PersistenceKitBackend {
    pub(super) fn list_jobs(
        &self,
        statuses: &[&str],
        stream_id: Option<&StreamId>,
    ) -> Result<Vec<Job>, QueueError> {
        let mut preds = vec![StoragePredicate::In(
            Self::col("status"),
            statuses.iter().map(|s| TypedValue::Text(s.to_string())).collect(),
        )];
        if let Some(s) = stream_id {
            preds.push(StoragePredicate::Eq(Self::col("stream_id"), TypedValue::Text(s.0.clone())));
        }
        let mut order = vec![OrderClause::descending(Self::col("status"))];
        order.extend(Self::claim_key_order());
        let rows = self.storage.row_store()
            .query(QUEUE_KIT_TABLE_NAME, Some(&StoragePredicate::all(preds)), &order, None, None)
            .map_err(storage_err)?;
        Ok(rows.iter().filter_map(|r| Self::decode_row(r).ok()).collect())
    }
}
