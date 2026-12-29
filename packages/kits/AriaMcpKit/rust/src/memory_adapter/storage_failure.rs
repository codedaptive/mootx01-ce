//! `storage_failure`, the adapter's storage-failure reply.

use crate::dispatch::error_result;
use std::fmt::Debug;

/// The storage-failure reply: an `isError` result with the
/// fixed text `Error: storage failure while <step>`. The underlying error goes
/// to stderr only, so the reply is the same in both ports.
pub(super) fn storage_failure(step: &str, error: &dyn Debug) -> serde_json::Value {
    eprintln!("memory tool: storage failure while {step}: {error:?}");
    error_result(&format!("Error: storage failure while {step}"))
}
