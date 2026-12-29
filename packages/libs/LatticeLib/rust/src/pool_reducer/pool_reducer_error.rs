// pool_reducer/pool_reducer_error.rs — PoolReducerError, the errors of reconciliation and reduction.

// ─── PoolReducerError ─────────────────────────────────────────────────────────

/// Errors raised while reconciling the artifact or reducing the pool.
#[derive(Debug)]
pub enum PoolReducerError {
    /// The table artifact could not be read or decoded.
    TableReadFailed(String),
    /// The table artifact could not be seeded, quarantined, or written.
    TableWriteFailed(String),
    /// The pool directory could not be read.
    PoolDirectoryUnreadable(String),
}
