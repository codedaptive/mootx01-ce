//! `ParentChainProvider`: the callback that names a changed row's cached Merkle ancestors.

use crate::types::{RowHandle, RowKey};

/// Callback that maps a changed row to its Merkle-aggregate parent chain.
/// Returns RowHandles for each ancestor whose cached aggregate must be
/// invalidated (e.g. [room, wing, estate]). Returns empty when no chain
/// invalidation is needed.
pub type ParentChainProvider = Box<dyn Fn(&str, RowKey) -> Vec<RowHandle> + Send + Sync>;
