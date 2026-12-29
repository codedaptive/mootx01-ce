// codechi:test rit
use super::*;
use crate::core::permissions::test_support::tmp;

#[test]
fn migrate_tiers_converges_an_old_all_ask_tiered_fixture() {
    let dir = tmp("migrate-converge");
    let p = dir.join("settings.json");
    // Simulates a pre-migration install with reads at ask.
    std::fs::write(
        &p,
        serde_json::to_string_pretty(&serde_json::json!({
            "permissions": {
                "allow": ["mcp__mootx01__moot_estate_ping", "mcp__plugin_mootx01_memory__moot_estate_ping"],
                "ask": [
                    "mcp__mootx01__moot_memory_search", "mcp__plugin_mootx01_memory__moot_memory_search",
                    "mcp__mootx01__moot_dream", "mcp__plugin_mootx01_memory__moot_dream",
                ],
                "deny": ["mcp__mootx01__moot_erase_memory", "mcp__plugin_mootx01_memory__moot_erase_memory"],
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let moved = migrate_tiers(&p).unwrap();
    assert_eq!(moved, 2, "search moves in both namespaces");

    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let allow: Vec<String> = v["permissions"]["allow"]
        .as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_string()).collect();
    let ask: Vec<String> = v["permissions"]["ask"]
        .as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_string()).collect();
    assert!(allow.contains(&"mcp__mootx01__moot_memory_search".to_string()));
    assert!(allow.contains(&"mcp__plugin_mootx01_memory__moot_memory_search".to_string()));
    assert!(!ask.contains(&"mcp__mootx01__moot_memory_search".to_string()));
    assert!(ask.contains(&"mcp__mootx01__moot_dream".to_string()), "a genuine mutation must stay in ask");
    assert!(ask.contains(&"mcp__plugin_mootx01_memory__moot_dream".to_string()));

    // Idempotent.
    assert_eq!(migrate_tiers(&p).unwrap(), 0);
}

#[test]
fn migrate_tiers_never_moves_an_entry_the_user_placed_in_deny() {
    let dir = tmp("migrate-deny-sacred");
    let p = dir.join("settings.json");
    std::fs::write(
        &p,
        br#"{"permissions":{"deny":["mcp__mootx01__moot_memory_search"]}}"#,
    )
    .unwrap();

    let moved = migrate_tiers(&p).unwrap();
    assert_eq!(moved, 0, "an entry already in deny must never be migrated");
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let deny: Vec<&str> = v["permissions"]["deny"].as_array().unwrap().iter().map(|e| e.as_str().unwrap()).collect();
    assert!(deny.contains(&"mcp__mootx01__moot_memory_search"), "user's explicit deny must survive migration");
}

#[test]
fn migrate_tiers_never_touches_a_foreign_entry() {
    let dir = tmp("migrate-foreign");
    let p = dir.join("settings.json");
    std::fs::write(
        &p,
        serde_json::to_string_pretty(&serde_json::json!({
            "permissions": {
                "allow": ["Bash(ls:*)", "mcp__other_server__some_tool"],
                "ask": ["mcp__mootx01__moot_memory_search"],
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let moved = migrate_tiers(&p).unwrap();
    assert_eq!(moved, 1, "only our own stale-tiered entry moves");
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let allow: Vec<&str> = v["permissions"]["allow"].as_array().unwrap().iter().map(|e| e.as_str().unwrap()).collect();
    assert!(allow.contains(&"Bash(ls:*)"));
    assert!(allow.contains(&"mcp__other_server__some_tool"));
    assert!(allow.contains(&"mcp__mootx01__moot_memory_search"));
}

#[test]
fn migrate_tiers_does_not_create_settings_file_when_nothing_moves() {
    let dir = tmp("migrate-no-create");
    let p = dir.join("settings.json");
    let moved = migrate_tiers(&p).unwrap();
    assert_eq!(moved, 0);
    assert!(!p.exists(), "migrate_tiers must not create settings.json when there is nothing to move");
}
