use std::collections::BTreeMap;

use persistence_kit::storage::StorageTransaction;
use persistence_kit::{IsolationLevel, StoragePredicate, TypedValue};

use super::{storage_err, PersistenceKitBackend, QUEUE_KIT_TABLE_NAME};
use crate::error::QueueError;

impl PersistenceKitBackend {
    pub(super) fn return_claimed_to_new(&self, guard: StoragePredicate) -> Result<usize, QueueError> {
        let pred = StoragePredicate::And(vec![
            StoragePredicate::Eq(Self::col("status"), TypedValue::Text("cur".to_string())),
            guard,
        ]);
        let mut moved: usize = 0;
        self.storage
            .transaction(IsolationLevel::Serializable, &mut |txn: &dyn StorageTransaction| {
                let mut update_vals = BTreeMap::new();
                update_vals.insert("status".to_string(), TypedValue::Text("new".to_string()));
                update_vals.insert("session_id".to_string(), TypedValue::Null);
                moved = txn.row_store().update(QUEUE_KIT_TABLE_NAME, update_vals, &pred)?;
                Ok(())
            })
            .map_err(storage_err)?;
        Ok(moved)
    }
}
