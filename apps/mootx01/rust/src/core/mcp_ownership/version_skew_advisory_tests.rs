// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;
use serde_json::json;

#[test]
fn version_skew_advisory_none_when_no_plugin() {
    let scratch = ScratchDir::new("mootx01-skew-1");
    let home = scratch.path().to_path_buf();
    std::fs::create_dir_all(&home).unwrap();
    assert_eq!(version_skew_advisory("mootx01@mootx01", "1.0.15", &home), None);
}

#[test]
fn version_skew_advisory_none_when_versions_match() {
    let scratch = ScratchDir::new("mootx01-skew-2");
    let home = scratch.path().to_path_buf();
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = json!({"version": 2, "plugins": {"mootx01@mootx01": [{"scope": "user", "installPath": "x", "version": "1.0.15"}]}});
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
    assert_eq!(version_skew_advisory("mootx01@mootx01", "1.0.15", &home), None);
}

#[test]
fn version_skew_advisory_plugin_ahead_suggests_upgrade() {
    // Plugin 1.0.15 > binary 1.0.11 → binary is stale → suggest mootx01 upgrade.
    let scratch = ScratchDir::new("mootx01-skew-3a");
    let home = scratch.path().to_path_buf();
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = json!({"version": 2, "plugins": {"mootx01@mootx01": [{"scope": "user", "installPath": "x", "version": "1.0.15"}]}});
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
    let advisory = version_skew_advisory("mootx01@mootx01", "1.0.11", &home).unwrap();
    assert!(advisory.contains("1.0.15"), "advisory must name plugin version");
    assert!(advisory.contains("1.0.11"), "advisory must name binary version");
    assert!(advisory.contains("mootx01 upgrade"),
        "plugin > binary: remedy is mootx01 upgrade; got: {advisory}");
    assert!(!advisory.contains("mootx01 install"),
        "should not suggest install when binary is stale; got: {advisory}");
}

#[test]
fn version_skew_advisory_binary_ahead_suggests_plugin_refresh() {
    // Binary 1.0.18 > plugin 1.0.15 → plugin is stale → suggest mootx01 install.
    let scratch = ScratchDir::new("mootx01-skew-3b");
    let home = scratch.path().to_path_buf();
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = json!({"version": 2, "plugins": {"mootx01@mootx01": [{"scope": "user", "installPath": "x", "version": "1.0.15"}]}});
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
    let advisory = version_skew_advisory("mootx01@mootx01", "1.0.18", &home).unwrap();
    assert!(advisory.contains("1.0.15"), "advisory must name plugin version");
    assert!(advisory.contains("1.0.18"), "advisory must name binary version");
    assert!(advisory.contains("mootx01 install"),
        "binary > plugin: remedy is mootx01 install; got: {advisory}");
    assert!(!advisory.contains("mootx01 upgrade"),
        "should not suggest upgrade when plugin is stale; got: {advisory}");
}
