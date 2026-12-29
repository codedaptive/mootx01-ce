// codechi:test zit
use std::collections::BTreeSet;

use serde_json::json;

use super::tool_list;

const ROWS: [(&str, bool, bool, bool); 28] = [
    ("moot_confirm_memory", false, true, false),
    ("moot_connection_proposals", true, false, false),
    ("moot_drain_status", true, false, false),
    ("moot_erase_memory", false, true, false),
    ("moot_estate_status", true, false, false),
    ("moot_fact_search", true, false, false),
    ("moot_file_fact", false, true, false),
    ("moot_file_memory", false, true, false),
    ("moot_lens_cohesion", true, false, false),
    ("moot_lens_contradiction", true, false, false),
    ("moot_lens_drift", true, false, false),
    ("moot_lens_keystones", true, false, false),
    ("moot_lens_theme_weather", true, false, false),
    ("moot_link_memories", false, true, false),
    ("moot_list_lenses", true, false, false),
    ("moot_memory_get", true, false, false),
    ("moot_memory_list", true, false, false),
    ("moot_memory_search", true, false, false),
    ("moot_move_memory", false, true, false),
    ("moot_read_journal", true, false, false),
    ("moot_rebuild_status", true, false, false),
    ("moot_recall_precise", true, false, false),
    ("moot_retire_fact", false, true, false),
    ("moot_review_fact", false, true, false),
    ("moot_review_tunnel", false, true, false),
    ("moot_timing_report", true, false, false),
    ("moot_update_memory", false, true, false),
    ("moot_withdraw_memory", false, true, false),
];

#[test]
fn annotation_vector_first_party_tools() {
    let tools = tool_list();
    let names: BTreeSet<&str> = tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect();
    let expected: BTreeSet<&str> = ROWS.iter().map(|row| row.0).collect();
    assert_eq!(names, expected);
    let mismatches: Vec<_> = ROWS
        .iter()
        .filter(|(name, read_only, destructive, open_world)| {
            let tool = tools.iter().find(|tool| tool["name"] == *name).unwrap();
            tool["annotations"]
                != json!({
                    "readOnlyHint": read_only,
                    "destructiveHint": destructive,
                    "openWorldHint": open_world,
                })
        })
        .map(|row| row.0)
        .collect();
    assert!(mismatches.is_empty(), "annotations differ for {mismatches:?}");
}
