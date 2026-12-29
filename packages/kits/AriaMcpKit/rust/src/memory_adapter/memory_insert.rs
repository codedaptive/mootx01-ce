//! `memory_insert`, the adapter's insert command.

use super::content_limits::{MAX_FILE_SIZE, SIZE_CAP_REFUSAL};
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
use crate::v2::codec::{optional_integer, V2InvalidArgument};
use std::collections::BTreeMap;

pub(super) fn memory_insert(args: &BTreeMap<String, JsonValue>, registry: &EstateRegistry, now_ms: i64) -> Result<serde_json::Value, JSONRPCError> {
    let path = validate_path(args, "path")?;
    let insert_line = match optional_integer(args, "insert_line").map_err(V2InvalidArgument::into_jsonrpc_error)? {
        Some(n) => n,
        None => return Ok(error_result("Error: missing 'insert_line' parameter")),
    };
    let insert_text = match string_argument(args, "insert_text")? {
        Some(s) => s,
        None => return Ok(error_result("Error: missing 'insert_text' parameter")),
    };
    let estate = registry.resolve_direct(args)?;
    let wing = or_reply!(read_wing(estate));
    let d = match find_drawer(&wing, path) {
        Some(d) => d,
        None => return Ok(error_result(&format!("Error: The path {path} does not exist"))),
    };
    let mut lines: Vec<&str> = d.content.split('\n').collect();
    let insert_line = match usize::try_from(insert_line) {
        Ok(n) if n <= lines.len() => n,
        _ => return Ok(error_result(&format!("Error: Invalid `insert_line` parameter: {insert_line}. It should be within the range of lines of the file: [0, {}]", lines.len()))),
    };
    let text = insert_text.strip_suffix('\n').unwrap_or(insert_text);
    lines.splice(insert_line..insert_line, text.split('\n'));
    let new_content = lines.join("\n");
    if new_content.len() > MAX_FILE_SIZE { return Ok(error_result(SIZE_CAP_REFUSAL)); }
    let room = path_to_room(path);
    or_reply!(file_drawer(estate, new_frame(&new_content, &room, &registry.server_identity, d.adjective_sensitivity()), path, now_ms));
    or_reply!(withdraw_drawer(estate, d, path, "memory insert supersession", now_ms));
    Ok(text_result(&format!("The file {path} has been edited.")))
}
