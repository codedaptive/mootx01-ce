//! StorageIntrospection: the capability trait for backends that report storage health.

use super::StorageStats;
use crate::error::StorageResult;

/// Optional capability extension for `Storage` backends that can report
/// DB-layer health statistics.
///
/// All three PersistenceKit backends implement this trait. External conformers
/// are not required to implement it; probe capability with a trait-object
/// downcast if needed (Rust does not support `as? T` syntax; use a separate
/// method on concrete types or an extension enum).
pub trait StorageIntrospection {
    /// Capture a point-in-time snapshot of backend health statistics.
    ///
    /// `now_secs` is the Unix timestamp (seconds) to stamp on the snapshot.
    /// Pass `SystemTime::now()` at the call site; never call time functions
    /// inside the engine (determinism rule).
    fn stats(&self, now_secs: i64) -> StorageResult<StorageStats>;
}
