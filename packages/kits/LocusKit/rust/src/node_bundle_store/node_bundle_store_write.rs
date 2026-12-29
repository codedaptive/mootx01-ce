use crate::error::LocusKitError;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::count_vector::CountVector256;

use super::table::TABLE;
use super::{BundleKind, NodeBundleStore};

impl NodeBundleStore {
    // -------------------------------------------------------------
    // Read and write
    // -------------------------------------------------------------

    /// Write (insert or replace) a node's bundle. Last write wins,
    /// which is correct for Bundle A recompute and Bundle B updates.
    pub fn put(
        &self,
        wing: &str,
        room: &str,
        kind: BundleKind,
        cv: &CountVector256,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let row_store = self.storage.row_store();
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("wing".to_string(), TypedValue::Text(wing.to_string()));
        values.insert("room".to_string(), TypedValue::Text(room.to_string()));
        values.insert(
            "bundleKind".to_string(),
            TypedValue::Text(kind.as_str().to_string()),
        );
        values.insert("n".to_string(), TypedValue::Int(i64::from(cv.n())));
        values.insert(
            "counts".to_string(),
            TypedValue::Blob(Self::encode_counts(cv)),
        );
        values.insert("updatedAt".to_string(), TypedValue::Timestamp(now));
        row_store
            .upsert(
                TABLE,
                values,
                &[
                    "wing".to_string(),
                    "room".to_string(),
                    "bundleKind".to_string(),
                ],
            )
            .map(|_| ())
            .map_err(LocusKitError::Storage)
    }
}
