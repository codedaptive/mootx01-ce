use serving_lib::JsonValue;

/// Pre-decode transform hook: receives (tool_name, arguments), returns
/// mutated arguments.  Runs before `AriaSurfaceDecoder` so a hook can remove
/// a key the strict decoder rejects.  No state threading — simpler than
/// ingress because counting must not happen here.
/// Arc rather than Box so registrations can be cloned — the test seam
/// field on `Dispatcher` needs to survive across multiple `handle` calls
/// on a shared reference.  Semantically equivalent to Box for single-owner
/// use; Arc just adds the reference count.
pub type PreDecodeHook = std::sync::Arc<
    dyn Fn(&str, JsonValue) -> Result<JsonValue, Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;
