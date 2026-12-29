//! `HashParentChainProvider`: the injected callback that names a row's Merkle parents.

use crate::types::RowKey;

/// Callback that returns the Merkle containment parent chain for a row.
///
/// Returns `(parent_node_id, grandparent_node_id)` — the two ancestor IDs
/// needed for dirty-chain propagation. Returns `None` when the row has no
/// parent chain (e.g. a root node or a table without Merkle rollup).
pub type HashParentChainProvider =
    Box<dyn Fn(&str, RowKey) -> Option<(uuid::Uuid, uuid::Uuid)> + Send + Sync>;
