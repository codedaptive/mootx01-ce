use serde_json::Value;

use crate::surface::{MemoryMutationRequest, SurfaceRequest};

use super::hint_for_erase::hint_for_erase;
use super::hint_for_file_memory::hint_for_file_memory;
use super::hint_for_lens_zero_results::hint_for_lens_zero_results;
use super::hint_for_link_memories::hint_for_link_memories;
use super::hint_for_memory_search::hint_for_memory_search;
use super::hint_for_migration_confirm::hint_for_migration_confirm;

// MARK: - Public entry point

/// Return a coaching hint for the given v2 tool call and result, or `None`
/// when no trigger fires.
///
/// Called from the coaching egress hook that
/// `chain_registry::aria_v2_production_registrations` builds, after the
/// coaching ingress hook's `record_call` and once the operation result is
/// available, and from the unit tests. The first matching trigger wins.
///
/// `pub(crate)` because `SurfaceRequest` is `pub(crate)` — this function is
/// an internal entry point, called only from that registration and the tests.
pub(crate) fn coaching_hint(request: &SurfaceRequest, result: &Value) -> Option<String> {
    // Hints never attach to error results. isError:true signals a refusal.
    if result.get("isError").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }

    match request {
        SurfaceRequest::MemorySearch(req) => hint_for_memory_search(&req.target, result),
        SurfaceRequest::FileMemory(req) => hint_for_file_memory(&req.content, result),
        SurfaceRequest::MemoryMutation(MemoryMutationRequest::Erase(req)) => {
            hint_for_erase(req.confirmation)
        }
        SurfaceRequest::MigrationConfirm(_) => hint_for_migration_confirm(result),
        SurfaceRequest::MemoryMutation(MemoryMutationRequest::Link(_)) => {
            hint_for_link_memories(result)
        }
        // Any recall-lens request: the recall verbs and the moot_lens_* tools.
        SurfaceRequest::Recall(_) => hint_for_lens_zero_results(result),
        _ => None,
    }
}
