//! `run`: route one admitted operation to its family.

use serde_json::{Map, Value};

use crate::first_party_provider::call::Call;

use super::normalize_names::normalize_names;

/// Run one admitted operation. `Err` is a lower or decode failure's message,
/// which the executor answers as `operation_failed`.
pub(in crate::first_party_provider) fn run(call: &Call<'_>, mut arguments: Map<String, Value>) -> Result<Value, String> {
    normalize_names(call.name, &mut arguments);
    match call.name {
        "moot_file_memory" | "moot_memory_get" | "moot_memory_search" => super::core_memory::run(call, &arguments),
        "moot_memory_list" => super::core_memory::list(call, &arguments),
        "moot_update_memory" | "moot_withdraw_memory" | "moot_erase_memory" | "moot_confirm_memory"
        | "moot_move_memory" | "moot_link_memories" | "moot_review_tunnel" => super::mutation::run(call, arguments),
        "moot_file_fact" | "moot_fact_search" | "moot_retire_fact" | "moot_review_fact"
        | "moot_connection_proposals" | "moot_read_journal" => super::journal::run(call, arguments),
        "moot_list_lenses" => super::list_lenses::run(call, &arguments),
        "moot_estate_status" | "moot_drain_status" | "moot_rebuild_status" | "moot_timing_report" =>
            super::diagnostics::run(call, &arguments),
        _ => super::recall::run(call, arguments),
    }
}
