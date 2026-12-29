//! `memory_delete`, the adapter's delete command.

use super::adapter_paths::MEMORIES_ROOT;
use super::children_of::children_of;
use super::find_drawer::find_drawer;
use super::read_wing::read_wing;
use super::validate_path::validate_path;
use super::vpath::vpath;
use super::withdraw_drawer::withdraw_drawer;
use crate::dispatch::{error_result, text_result};
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JsonValue};
use std::collections::BTreeMap;

pub(super) fn memory_delete(args: &BTreeMap<String, JsonValue>, registry: &EstateRegistry, now_ms: i64) -> Result<serde_json::Value, JSONRPCError> {
    let path = validate_path(args, "path")?;
    if path == MEMORIES_ROOT || path == format!("{MEMORIES_ROOT}/") { return Ok(error_result("Error: Cannot delete the memory root directory")); }
    let estate = registry.resolve_direct(args)?;
    let wing = or_reply!(read_wing(estate));
    if let Some(d) = find_drawer(&wing, path) {
        or_reply!(withdraw_drawer(estate, d, path, &format!("memory delete: {path}"), now_ms));
        return Ok(text_result(&format!("Successfully deleted {path}")));
    }
    let ch = children_of(&wing, path);
    if ch.is_empty() { return Ok(error_result(&format!("Error: The path {path} does not exist"))); }
    let reason = format!("memory delete (recursive): {path}");
    for (c, room) in ch {
        or_reply!(withdraw_drawer(estate, c, &vpath(room), &reason, now_ms));
    }
    Ok(text_result(&format!("Successfully deleted {path}")))
}
