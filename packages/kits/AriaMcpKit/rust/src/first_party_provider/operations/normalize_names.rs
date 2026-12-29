//! `normalize_names`: translate the native caller's argument names to the v2
//! decoders' names.

use serde_json::{Map, Value};

/// The native caller's established argument names are the 1.1 grammar; the
/// v2 decoders keep their own names, so the names are translated once here.
pub(super) fn normalize_names(name: &str, arguments: &mut Map<String, Value>) {
    let renames: &[(&str, &str)] = match name {
        "moot_update_memory" | "moot_withdraw_memory" | "moot_confirm_memory" => &[("id", "memory_id")],
        "moot_erase_memory" => &[("id", "memory_id"), ("confirmed", "confirmation")],
        "moot_move_memory" => &[("id", "memory_id"), ("location", "room")],
        "moot_review_tunnel" => &[("verdict", "decision")],
        "moot_retire_fact" => &[("id", "fact_id")],
        _ => &[],
    };
    for (source, destination) in renames {
        if let Some(value) = arguments.remove(*source) {
            arguments.insert((*destination).to_owned(), value);
        }
    }
}
