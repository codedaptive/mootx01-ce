//! `dispatch_memory`, the entry point of the memory_20250818 adapter tool.

use super::memory_create::memory_create;
use super::memory_delete::memory_delete;
use super::memory_insert::memory_insert;
use super::memory_rename::memory_rename;
use super::memory_str_replace::memory_str_replace;
use super::memory_view::memory_view;
use crate::dispatch::error_result;
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JsonValue};
use std::collections::BTreeMap;

/// Dispatch the Anthropic memory_20250818 adapter tool.
///
/// Check order: `command`; the path guard on each path
/// argument in the Interface's argument-table order; each other argument in
/// that order, its type before its presence; `estateID`, resolved once per
/// call; then the first estate read.
pub fn dispatch_memory(
    args: &BTreeMap<String, JsonValue>,
    registry: &EstateRegistry,
    memory_on: bool,
    now_ms: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    if !memory_on {
        return Ok(error_result(
            "memory tool is disabled; run `mootx01 enable memory-tool` to activate it",
        ));
    }
    let command = match args.get("command").and_then(|v| v.as_str()) {
        Some(s) => s,
        None => return Ok(error_result("Error: missing or invalid 'command' parameter")),
    };
    match command {
        "view" => memory_view(args, registry),
        "create" => memory_create(args, registry, now_ms),
        "str_replace" => memory_str_replace(args, registry, now_ms),
        "insert" => memory_insert(args, registry, now_ms),
        "delete" => memory_delete(args, registry, now_ms),
        "rename" => memory_rename(args, registry, now_ms),
        _ => Ok(error_result(&format!("Error: unknown command {command}"))),
    }
}
