// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;
use serde_json::json;
use crate::core::mcp_ownership::test_support::write_installed;

#[test]
fn is_plugin_installed_false_when_absent() {
    let scratch = ScratchDir::new("mootx01-plugin-detect");
    let home = scratch.path().to_path_buf();
    std::fs::create_dir_all(&home).unwrap();
    assert!(!is_plugin_installed("mootx01@mootx01", &home));
}

#[test]
fn is_plugin_installed_false_when_only_other_plugins_listed() {
    let scratch = ScratchDir::new("mootx01-plugin-detect-other");
    let home = scratch.path();
    write_installed(home, "other@marketplace");
    assert!(is_plugin_installed("other@marketplace", home), "the unrelated entry is readable");
    assert!(!is_plugin_installed("mootx01@mootx01", home));
}

#[test]
fn is_plugin_installed_true_when_present() {
    let scratch = ScratchDir::new("mootx01-plugin-detect-2");
    let home = scratch.path().to_path_buf();
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = json!({
        "version": 2,
        "plugins": {
            "mootx01@mootx01": [{"scope": "user", "installPath": "x", "version": "1.0.15"}],
        },
    });
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
    assert!(is_plugin_installed("mootx01@mootx01", &home));
}

#[test]
fn is_plugin_installed_false_when_entry_array_empty() {
    let scratch = ScratchDir::new("mootx01-plugin-detect-3");
    let home = scratch.path().to_path_buf();
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = json!({"version": 2, "plugins": {"mootx01@mootx01": []}});
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
    assert!(!is_plugin_installed("mootx01@mootx01", &home));
}
