use std::fs;

use mootx01_cli::commands::install_convergence::migrate_permission_tiers;
use serde_json::json;

#[test]
fn preserves_allow_entries_across_permission_migration() {
    let home = tempfile::tempdir().unwrap();
    let settings = home.path().join(".claude/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    let entries = [
        "mcp__mootx01__moot_dream",
        "mcp__plugin_mootx01_memory__moot_dream",
        "mcp__mootx01__moot_erase_memory",
        "mcp__plugin_mootx01_memory__moot_erase_memory",
    ];
    fs::write(&settings, serde_json::to_vec(&json!({"permissions": {"allow": entries}})).unwrap()).unwrap();
    migrate_permission_tiers(home.path());
    let result: serde_json::Value = serde_json::from_slice(&fs::read(&settings).unwrap()).unwrap();
    for entry in entries {
        assert!(result["permissions"]["allow"].as_array().unwrap().iter().any(|v| v == entry), "missing allow: {entry}");
        for tier in ["ask", "deny"] {
            assert!(!result["permissions"][tier].as_array().is_some_and(|values| values.iter().any(|v| v == entry)), "unexpected {tier}: {entry}");
        }
    }
}

#[test]
fn moves_write_tools_from_ask_to_allow_across_permission_migration() {
    let home = tempfile::tempdir().unwrap();
    let settings = home.path().join(".claude/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    let entries = [
        "mcp__mootx01__moot_confirm_memory", "mcp__plugin_mootx01_memory__moot_confirm_memory",
        "mcp__mootx01__moot_move_memory", "mcp__plugin_mootx01_memory__moot_move_memory",
        "mcp__mootx01__moot_retire_fact", "mcp__plugin_mootx01_memory__moot_retire_fact",
        "mcp__mootx01__moot_update_memory", "mcp__plugin_mootx01_memory__moot_update_memory",
        "mcp__mootx01__moot_withdraw_memory", "mcp__plugin_mootx01_memory__moot_withdraw_memory",
    ];
    fs::write(&settings, serde_json::to_vec(&json!({"permissions": {"ask": entries}})).unwrap()).unwrap();
    migrate_permission_tiers(home.path());
    let result: serde_json::Value = serde_json::from_slice(&fs::read(&settings).unwrap()).unwrap();
    for entry in entries {
        assert!(result["permissions"]["allow"].as_array().is_some_and(|values| values.iter().any(|v| v == entry)), "missing allow: {entry}");
        assert!(!result["permissions"]["ask"].as_array().is_some_and(|values| values.iter().any(|v| v == entry)), "unexpected ask: {entry}");
    }
}
