// pool_reducer/pool_reduce_result_impl.rs — PoolReduceResult::is_noop.

use super::PoolReduceResult;

impl PoolReduceResult {
    /// True when no submission files were consumed or quarantined.
    pub fn is_noop(&self) -> bool {
        self.consumed == 0 && self.quarantined == 0
    }
}
