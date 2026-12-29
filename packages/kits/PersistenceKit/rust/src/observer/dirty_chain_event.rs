//! DirtyChainEvent: the dirty-chain notification the hash-on-write hook emits.

use substrate_types::content_hash::ContentHash;

/// A dirty-chain notification emitted by the hash-on-write hook.
///
/// When a row in a hashable table is written (insert, update, or upsert),
/// the `HashingRowStore` computes the row's content hash and emits this
/// event carrying the three-identifier dirty chain: the changed row's UUID
/// and its two ancestors in the Merkle containment hierarchy. These IDs are
/// the minimum payload for dirty-chain incremental re-rooting.
///
/// PersistenceKit does not assign meaning to the parent IDs — the consuming
/// kit's `ParentChainProvider` callback supplies them. A consumer that has
/// no parent chain (or whose table is not hashable) never sees this event.
///
/// Consumed by:
/// - CachingRowStore, to invalidate cached Merkle roots
/// - Merkle rollup, to recompute affected subtrees
#[derive(Debug, Clone)]
pub struct DirtyChainEvent {
    /// The row that was written. Named `changed_row_id` (not `changed_drawer_id`)
    /// because PersistenceKit operates on generic rows — LocusKit maps this
    /// to drawer/node semantics at its own layer.
    pub changed_row_id: uuid::Uuid,
    /// The immediate parent node in the containment hierarchy.
    pub parent_node_id: uuid::Uuid,
    /// The grandparent node in the containment hierarchy.
    pub grandparent_node_id: uuid::Uuid,
    /// The content hash computed by the hash-on-write hook.
    pub content_hash: ContentHash,
    /// The table the row belongs to.
    pub table: String,
}
