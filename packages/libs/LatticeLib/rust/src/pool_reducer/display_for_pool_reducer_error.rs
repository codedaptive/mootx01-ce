// pool_reducer/display_for_pool_reducer_error.rs — PoolReducerError's Display text.

use super::PoolReducerError;

impl std::fmt::Display for PoolReducerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PoolReducerError::TableReadFailed(msg) => write!(f, "table read failed: {}", msg),
            PoolReducerError::TableWriteFailed(msg) => write!(f, "table write failed: {}", msg),
            PoolReducerError::PoolDirectoryUnreadable(msg) => {
                write!(f, "pool directory unreadable: {}", msg)
            }
        }
    }
}
