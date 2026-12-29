//! `HashOnWriteConfig`: which tables hash on write, and the two callbacks.

use super::{ContentHashProvider, HashParentChainProvider};
use std::collections::HashSet;

/// Configuration for the hash-on-write hook.
pub struct HashOnWriteConfig {
    /// The set of table names marked hashable in the schema.
    pub hashable_tables: HashSet<String>,
    /// Computes a ContentHash for a row's values.
    pub hash_provider: ContentHashProvider,
    /// Returns the Merkle containment parent chain for a row.
    pub parent_chain_provider: HashParentChainProvider,
}
