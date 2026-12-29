//! `memory_view`, the adapter's view command, with its `view_range` parsing.

use super::adapter_paths::MEMORIES_ROOT;
use super::children_of::children_of;
use super::find_drawer::find_drawer;
use super::read_wing::read_wing;
use super::validate_path::validate_path;
use super::vpath::vpath;
use crate::dispatch::{error_result, text_result};
use crate::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCError, JsonValue};
use std::collections::BTreeMap;

/// The refusal for a two-part `view_range` whose parts are not both integers.
const VIEW_RANGE_REFUSAL: &str = "Error: Invalid `view_range` parameter: elements must be integers";

/// Parse a `view_range` argument into `(start, end)`.
///
/// A `"start,end"` string splits on "," keeping empty parts and trims each
/// part; a `[start, end]` array must hold two JSON integers. Any other part
/// or element count, and any other JSON type, yields `Ok(None)` (the whole
/// file). Two parts or elements that are not both integers yield `Err(())`.
fn parse_view_range(value: Option<&JsonValue>) -> Result<Option<(i64, i64)>, ()> {
    match value {
        Some(JsonValue::String(text)) => {
            let parts: Vec<&str> = text.split(',').map(str::trim).collect();
            if parts.len() != 2 { return Ok(None); }
            match (parts[0].parse::<i64>(), parts[1].parse::<i64>()) {
                (Ok(start), Ok(end)) => Ok(Some((start, end))),
                _ => Err(()),
            }
        }
        Some(JsonValue::Array(items)) => {
            if items.len() != 2 { return Ok(None); }
            match (&items[0], &items[1]) {
                (JsonValue::Integer(start), JsonValue::Integer(end)) => Ok(Some((*start, *end))),
                _ => Err(()),
            }
        }
        _ => Ok(None),
    }
}

/// The 1-based line span a parsed `view_range` selects from `line_count`
/// lines, as `(first, last)` with `first` inclusive and `last` exclusive in
/// 0-based terms, or `None` for the whole file. `start` is floored at 1;
/// `end` of -1 means the last line, otherwise it is clamped to
/// `[0, line_count]`. A start past the end of the file, or past `end + 1`,
/// selects the whole file. All arithmetic is in i64, so no input traps.
fn view_range_span(start: i64, end: i64, line_count: usize) -> Option<(usize, usize)> {
    let n = i64::try_from(line_count).unwrap_or(i64::MAX);
    let s = start.max(1);
    let e = if end == -1 { n } else { end.max(0).min(n) };
    if s <= n && s - 1 <= e {
        // 1 <= s <= n and 0 <= e <= n, so both fit in usize.
        Some(((s - 1) as usize, e as usize))
    } else {
        None
    }
}

pub(super) fn memory_view(args: &BTreeMap<String, JsonValue>, registry: &EstateRegistry) -> Result<serde_json::Value, JSONRPCError> {
    let path = validate_path(args, "path")?;
    let estate = registry.resolve_direct(args)?;
    let wing = or_reply!(read_wing(estate));
    if path == MEMORIES_ROOT || path == format!("{MEMORIES_ROOT}/") {
        let mut listing = vec![format!("4.0K\t{MEMORIES_ROOT}")];
        let mut seen = std::collections::HashSet::new();
        for (_, room) in &wing {
            listing.push(format!("1.0K\t{}", vpath(room)));
            let parts: Vec<&str> = room.split('/').collect();
            if parts.len() > 1 {
                let p = format!("{MEMORIES_ROOT}/{}", parts[0]);
                if seen.insert(p.clone()) { listing.insert(1, format!("4.0K\t{p}")); }
            }
        }
        return Ok(text_result(&format!(
            "Here're the files and directories up to 2 levels deep in {path}, excluding hidden items and node_modules:\n{}", listing.join("\n"))));
    }
    match find_drawer(&wing, path) {
        Some(d) => {
            let mut lines: Vec<&str> = d.content.split('\n').collect();
            // start_offset: the 1-based line number of lines[0] after any view_range slice.
            let mut start_offset: usize = 1;

            // view_range: a "start,end" string or a [start, end] integer pair
            // (`parse_view_range`); two parts that are not both integers are
            // refused, and the span rule is `view_range_span`.
            let range = match parse_view_range(args.get("view_range")) {
                Ok(range) => range,
                Err(()) => return Ok(error_result(VIEW_RANGE_REFUSAL)),
            };
            if let Some((first, last)) = range.and_then(|(s, e)| view_range_span(s, e, lines.len())) {
                lines = lines[first..last].to_vec();
                start_offset = first + 1;
            }

            // Hard line limit, kept equal to Swift's 999,999-line cap for wire compatibility.
            if lines.len() > 999_999 {
                return Ok(error_result(&format!("File {path} exceeds maximum line limit of 999,999 lines.")));
            }

            let numbered: Vec<String> = lines.iter().enumerate()
                .map(|(i, l)| format!("{:6}\t{l}", i + start_offset))
                .collect();
            Ok(text_result(&format!("Here's the content of {path} with line numbers:\n{}", numbered.join("\n"))))
        }
        None => {
            let ch = children_of(&wing, path);
            if !ch.is_empty() {
                let mut l = vec![format!("4.0K\t{path}")];
                for (_, r) in &ch { l.push(format!("1.0K\t{}", vpath(r))); }
                return Ok(text_result(&format!("Here're the files and directories up to 2 levels deep in {path}, excluding hidden items and node_modules:\n{}", l.join("\n"))));
            }
            Ok(error_result(&format!("The path {path} does not exist. Please provide a valid path.")))
        }
    }
}
