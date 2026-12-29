//! `memory_rename`, the adapter's rename command.

use super::adapter_paths::MEMORIES_ROOT;
use super::file_drawer::file_drawer;
use super::find_drawer::find_drawer;
use super::new_frame::new_frame;
use super::path_to_room::path_to_room;
use super::read_wing::read_wing;
use super::validate_path::validate_path;
use super::withdraw_drawer::withdraw_drawer;
use crate::dispatch::{error_result, text_result};
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JsonValue};
use std::collections::BTreeMap;

pub(super) fn memory_rename(args: &BTreeMap<String, JsonValue>, registry: &EstateRegistry, now_ms: i64) -> Result<serde_json::Value, JSONRPCError> {
    let old_path = validate_path(args, "old_path")?;
    let new_path = validate_path(args, "new_path")?;
    if old_path == MEMORIES_ROOT { return Ok(error_result("Error: Cannot rename the memory root directory")); }
    let estate = registry.resolve_direct(args)?;
    let wing = or_reply!(read_wing(estate));
    let d = match find_drawer(&wing, old_path) {
        Some(d) => d,
        None => return Ok(error_result(&format!("Error: The path {old_path} does not exist"))),
    };
    if find_drawer(&wing, new_path).is_some() { return Ok(error_result(&format!("Error: The destination {new_path} already exists"))); }
    let new_room = path_to_room(new_path);
    or_reply!(file_drawer(estate, new_frame(&d.content, &new_room, &registry.server_identity,
        d.adjective_sensitivity()), new_path, now_ms));
    or_reply!(withdraw_drawer(estate, d, old_path, &format!("memory rename: {old_path} → {new_path}"), now_ms));
    Ok(text_result(&format!("Successfully renamed {old_path} to {new_path}")))
}
