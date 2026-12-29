//! `execute_memory_list`: one memory list page, run and rendered.

use super::*;

pub(crate) fn execute_memory_list(
    request: crate::v2::memory_list::MemoryListRequest,
    registry: &crate::estate_registry::EstateRegistry,
    cursors: &Arc<crate::v2::memory_list::MemoryListCursorStore>,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    let authority = SelectedMemoryListAuthority { registry };
    let provider = crate::v2::memory_list_snapshot_provider::AriaMemoryListSnapshotProvider::new(
        Arc::clone(&registry.default.coord),
        authority,
        crate::result_composer::iso8601_flex,
        crate::v2::event_window::provider_window,
    );
    let service = crate::v2::memory_list::MemoryListService::new_with_cursor_store(
        provider,
        selected_memory_list_estate_id(registry),
        Arc::clone(cursors),
    );
    match service.list(request, now_millis) {
        Ok(page) => crate::v2::render::success(
            crate::v2::memory_list::MEMORY_LIST_TOOL,
            &page,
            meta,
            &format!("Enumerated {} authorized memories from a complete current inventory.", page.memories.len()),
        ).map_err(jsonrpc_internal),
        Err(error) => Ok(memory_list_refusal(error, meta)),
    }
}

fn memory_list_refusal(
    error: crate::v2::memory_list::MemoryListError,
    meta: &crate::v2::render::V2ResultMeta,
) -> serde_json::Value {
    crate::v2::render::refusal(
        crate::v2::memory_list::MEMORY_LIST_TOOL,
        &crate::v2::render::V2OperationalRefusal {
            code: error.code.to_owned(),
            message: error.message,
            retryable: error.retryable,
            recovery: None,
        },
        meta,
    )
}
