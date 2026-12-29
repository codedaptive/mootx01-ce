//! `HashingRowStore` construction and the hash-on-write helpers its writes call.

use super::{AugmentResult, HashOnWriteConfig, HashingRowStore};
use crate::observer::{DirtyChainEvent, DirtyChainHub};
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::types::{RowKey, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

impl HashingRowStore {
    /// Constructs a new `HashingRowStore`.
    ///
    /// - `backing`: The RowStore to wrap (typically a CachingRowStore
    ///   or a raw backend).
    /// - `config`: Hash-on-write configuration with hashable table set,
    ///   hash provider callback, and parent chain provider callback.
    /// - `dirty_chain_hub`: Optional hub for fan-out of dirty-chain events.
    ///   Pass `None` for backends that don't support observation.
    pub fn new(
        backing: Arc<dyn RowStore>,
        config: HashOnWriteConfig,
        dirty_chain_hub: Option<Arc<DirtyChainHub>>,
    ) -> Self {
        HashingRowStore {
            backing,
            config,
            dirty_chain_hub,
        }
    }

    /// Computes a content hash for a hashable row where the row key is already
    /// known (from a predicate or conflict-column lookup) and `merged_values`
    /// is the full committed row state after applying SET / incoming values.
    ///
    /// Used by `update` and `upsert` on the update path. Unlike
    /// `augment_with_hash`, this variant does not extract the row key from the
    /// values map — the caller supplies it directly, allowing correct hash
    /// computation even when the incoming values map omits the "id" column
/// (e.g. a partial SET dict in an UPDATE statement).
    pub(super) fn augment_with_hash_for_known_key(
        &self,
        table: &str,
        row_key: RowKey,
        merged_values: BTreeMap<String, TypedValue>,
    ) -> (BTreeMap<String, TypedValue>, Option<AugmentResult>) {
        if !self.config.hashable_tables.contains(table) {
            return (merged_values, None);
        }
        // Strip the existing `content_hash` from the input before computing the
        // new hash. The INSERT path (`augment_with_hash`) calls hash_provider with
        // values that do NOT yet include `content_hash` (it is added afterwards).
        // Stripping here ensures the hash function always receives the same column
        // set — the row's data columns — regardless of whether this is an insert
        // or an update/upsert. Without this strip, the UPDATE path would hash the
        // old `content_hash` column value along with the data columns, producing a
        // result that diverges from what the INSERT path would compute for identical
        // data.
        let mut hash_input = merged_values.clone();
        hash_input.remove("content_hash");
        let content_hash = (self.config.hash_provider)(table, row_key, &hash_input);
        let mut augmented = merged_values;
        augmented.insert("content_hash".to_string(), TypedValue::Blob(content_hash.bytes().to_vec()));
        let chain = match (self.config.parent_chain_provider)(table, row_key) {
            Some(c) => c,
            None => return (augmented, None),
        };
        (augmented, Some(AugmentResult {
            row_key,
            content_hash,
            parent_node_id: chain.0,
            grandparent_node_id: chain.1,
        }))
    }

    /// Computes the content hash for hashable tables and merges the
    /// `content_hash` column into the values map. Non-hashable tables
    /// return the original values unchanged. Hash is computed BEFORE
    /// the backing write so the column is stored atomically with the
    /// row (node-tree integrity — synchronous with the write).
    pub(super) fn augment_with_hash(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> (BTreeMap<String, TypedValue>, Option<AugmentResult>) {
        if !self.config.hashable_tables.contains(table) {
            return (values, None);
        }

        // Extract row key from the "id" column (UUID primary key by convention).
        let row_key = match values.get("id") {
            Some(TypedValue::Uuid(uuid)) => *uuid,
            _ => return (values, None),
        };

        let content_hash = (self.config.hash_provider)(table, row_key, &values);

        // Merge content_hash column into the row values.
        let mut augmented = values;
        augmented.insert("content_hash".to_string(), TypedValue::Blob(content_hash.bytes().to_vec()));

        let chain = match (self.config.parent_chain_provider)(table, row_key) {
            Some(c) => c,
            None => return (augmented, None),
        };

        (augmented, Some(AugmentResult {
            row_key,
            content_hash,
            parent_node_id: chain.0,
            grandparent_node_id: chain.1,
        }))
    }

    /// Emits a dirty-chain event to the hub.
    pub(super) fn emit_dirty_chain(&self, table: &str, result: &AugmentResult) {
        let event = DirtyChainEvent {
            changed_row_id: result.row_key,
            parent_node_id: result.parent_node_id,
            grandparent_node_id: result.grandparent_node_id,
            content_hash: result.content_hash,
            table: table.to_string(),
        };
        if let Some(hub) = &self.dirty_chain_hub {
            hub.emit(event);
        }
    }

    /// Extracts a single UUID row key from an equality predicate.
    /// Returns `None` for compound/range predicates (batch updates
    /// skip the hash-on-write hook).
    pub(super) fn extract_single_row_key(predicate: &StoragePredicate) -> Option<RowKey> {
        if let StoragePredicate::Eq(_, TypedValue::Uuid(uuid)) = predicate {
            Some(*uuid)
        } else {
            None
        }
    }
}
