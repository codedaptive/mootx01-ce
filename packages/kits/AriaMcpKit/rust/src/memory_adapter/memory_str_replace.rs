//! `memory_str_replace`, the adapter's str_replace command.

use super::content_limits::{EMPTY_CONTENT_REFUSAL, MAX_FILE_SIZE, SIZE_CAP_REFUSAL};
use super::file_drawer::file_drawer;
use super::find_drawer::find_drawer;
use super::new_frame::new_frame;
use super::path_to_room::path_to_room;
use super::read_wing::read_wing;
use super::string_argument::string_argument;
use super::validate_path::validate_path;
use super::withdraw_drawer::withdraw_drawer;
use crate::dispatch::{error_result, text_result};
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JsonValue};
use std::collections::BTreeMap;

pub(super) fn memory_str_replace(args: &BTreeMap<String, JsonValue>, registry: &EstateRegistry, now_ms: i64) -> Result<serde_json::Value, JSONRPCError> {
    let path = validate_path(args, "path")?;
    let old_str = match string_argument(args, "old_str")? {
        Some(s) => s,
        None => return Ok(error_result("Error: missing 'old_str' parameter")),
    };
    let new_str = string_argument(args, "new_str")?.unwrap_or_default();
    let estate = registry.resolve_direct(args)?;
    let wing = or_reply!(read_wing(estate));
    let d = match find_drawer(&wing, path) {
        Some(d) => d,
        None => return Ok(error_result(&format!("Error: The path {path} does not exist. Please provide a valid path."))),
    };
    if !d.content.contains(old_str) {
        return Ok(error_result(&format!("No replacement was performed, old_str `{old_str}` did not appear verbatim in {path}.")));
    }
    if d.content.matches(old_str).count() > 1 {
        let ln: Vec<String> = d.content.split('\n').enumerate().filter(|(_, l)| l.contains(old_str)).map(|(i, _)| (i+1).to_string()).collect();
        return Ok(error_result(&format!("No replacement was performed. Multiple occurrences of old_str `{old_str}` in lines: {}. Please ensure it is unique", ln.join(", "))));
    }
    let new_content = d.content.replacen(old_str, new_str, 1);
    if new_content.is_empty() { return Ok(error_result(EMPTY_CONTENT_REFUSAL)); }
    if new_content.len() > MAX_FILE_SIZE { return Ok(error_result(SIZE_CAP_REFUSAL)); }
    let room = path_to_room(path);
    or_reply!(file_drawer(estate, new_frame(&new_content, &room, &registry.server_identity, d.adjective_sensitivity()), path, now_ms));
    or_reply!(withdraw_drawer(estate, d, path, "memory str_replace supersession", now_ms));
    Ok(text_result("The memory file has been edited."))
}
