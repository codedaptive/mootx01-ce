// codechi:test zit
use super::*;
use crate::core::permissions::test_support::tmp;

#[test]
fn has_any_moot_entries_false_then_true() {
    let dir = tmp("has-any");
    let p = dir.join("settings.json");
    assert!(!has_any_moot_entries(&p), "absent file");

    std::fs::write(&p, br#"{"permissions":{"allow":["Bash(ls:*)"]}}"#).unwrap();
    assert!(!has_any_moot_entries(&p), "foreign-only file");

    std::fs::write(&p, br#"{"permissions":{"deny":["mcp__plugin_mootx01_memory__moot_erase_memory"]}}"#).unwrap();
    assert!(has_any_moot_entries(&p), "plugin-namespace entry must count");
}
