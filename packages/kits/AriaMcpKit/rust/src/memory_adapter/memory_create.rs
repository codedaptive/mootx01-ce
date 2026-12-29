//! `memory_create`, the adapter's create command.

use super::content_limits::{EMPTY_CONTENT_REFUSAL, MAX_FILE_SIZE, SIZE_CAP_REFUSAL};
use super::file_drawer::file_drawer;
use super::find_drawer::find_drawer;
use super::new_frame::new_frame;
use super::path_to_room::path_to_room;
use super::read_wing::read_wing;
use super::string_argument::string_argument;
use super::validate_path::validate_path;
use crate::dispatch::{error_result, text_result};
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JsonValue};
use locus_kit::adjectives::AdjectiveSensitivity;
use std::collections::BTreeMap;

pub(super) fn memory_create(args: &BTreeMap<String, JsonValue>, registry: &EstateRegistry, now_ms: i64) -> Result<serde_json::Value, JSONRPCError> {
    let path = validate_path(args, "path")?;
    let file_text = match string_argument(args, "file_text")? {
        Some(s) => s,
        None => return Ok(error_result("Error: missing 'file_text' parameter")),
    };
    if file_text.is_empty() { return Ok(error_result(EMPTY_CONTENT_REFUSAL)); }
    if file_text.len() > MAX_FILE_SIZE { return Ok(error_result(SIZE_CAP_REFUSAL)); }
    let estate = registry.resolve_direct(args)?;
    let wing = or_reply!(read_wing(estate));
    if find_drawer(&wing, path).is_some() { return Ok(error_result(&format!("Error: File {path} already exists"))); }
    let room = path_to_room(path);
    or_reply!(file_drawer(estate, new_frame(file_text, &room, &registry.server_identity, AdjectiveSensitivity::Normal), path, now_ms));
    Ok(text_result(&format!("File created successfully at: {path}")))
}
