// novel_token_cache/pool_entry_impl.rs — PoolEntry's constructor.

use super::PoolEntry;

impl PoolEntry {
    pub fn new(token: impl Into<String>, tag: impl Into<String>) -> Self {
        PoolEntry { token: token.into(), tag: tag.into() }
    }
}
