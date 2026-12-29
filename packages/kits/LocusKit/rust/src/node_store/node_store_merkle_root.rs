use crate::error::LocusKitError;
use crate::id_binding::id_eq;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::merkle_root::MerkleRoot;
use uuid::Uuid;

use super::col::col;
use super::{NodeStore, T_NODES};

impl NodeStore {
    // ------------------------------------------------------------------
    // Merkle root update (NT-L3)
    // ------------------------------------------------------------------

    /// Update a node's merkle_root column.
    ///
    /// Called by the Merkle rollup after recomputing a subtree. The
    /// MerkleRoot's 32 raw bytes are stored as a BLOB (NT-Q1).
    pub fn update_merkle_root(
        &self,
        node_id: Uuid,
        merkle_root: &MerkleRoot,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let mut values = BTreeMap::new();
        values.insert("merkle_root".into(), TypedValue::Blob(merkle_root.bytes().to_vec()));
        values.insert("updated_at".into(), TypedValue::Timestamp(now));

        self.storage
            .row_store()
            .update(
                T_NODES,
                values,
                &id_eq(col("id"), &node_id),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }
}
