use std::collections::BTreeSet;

use super::PalaceExpectedTool;

/// The manifest the pump is written against — the tools it drives and the arg
/// facts a faithful call depends on. Verified against the live mempalace-mcp
/// surface (v3.3.3).
pub fn expected_manifest() -> Vec<PalaceExpectedTool> {
    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }
    vec![
        // --- write tools, one per noun ---
        PalaceExpectedTool {
            name: "mempalace_add_drawer".to_owned(),
            required_args: set(&["wing", "room", "content"]),
            supplied_args: set(&["wing", "room", "content", "source_file", "added_by"]),
        },
        PalaceExpectedTool {
            name: "mempalace_create_tunnel".to_owned(),
            required_args: set(&["source_wing", "source_room", "target_wing", "target_room"]),
            supplied_args: set(&[
                "source_wing",
                "source_room",
                "target_wing",
                "target_room",
                "source_drawer_id",
                "target_drawer_id",
                "label",
            ]),
        },
        PalaceExpectedTool {
            name: "mempalace_kg_add".to_owned(),
            required_args: set(&["subject", "predicate", "object"]),
            supplied_args: set(&["subject", "predicate", "object", "valid_from", "source_closet"]),
        },
        PalaceExpectedTool {
            name: "mempalace_diary_write".to_owned(),
            required_args: set(&["agent_name", "entry"]),
            supplied_args: set(&["agent_name", "entry", "topic", "wing"]),
        },
        // --- read / verify tools ---
        PalaceExpectedTool {
            name: "mempalace_get_drawer".to_owned(),
            required_args: set(&["drawer_id"]),
            supplied_args: set(&["drawer_id"]),
        },
        PalaceExpectedTool {
            name: "mempalace_list_tunnels".to_owned(),
            required_args: set(&[]),
            supplied_args: set(&["wing", "room", "limit", "offset"]),
        },
        PalaceExpectedTool {
            name: "mempalace_kg_query".to_owned(),
            required_args: set(&["entity"]),
            supplied_args: set(&["entity", "limit"]),
        },
        PalaceExpectedTool {
            name: "mempalace_diary_read".to_owned(),
            required_args: set(&["agent_name"]),
            supplied_args: set(&["agent_name", "topic", "limit"]),
        },
        PalaceExpectedTool {
            name: "mempalace_list_drawers".to_owned(),
            required_args: set(&[]),
            supplied_args: set(&["wing", "room", "limit", "offset"]),
        },
        PalaceExpectedTool {
            name: "mempalace_search".to_owned(),
            required_args: set(&["query"]),
            supplied_args: set(&["query", "limit", "wing", "room", "max_distance", "context"]),
        },
    ]
}
