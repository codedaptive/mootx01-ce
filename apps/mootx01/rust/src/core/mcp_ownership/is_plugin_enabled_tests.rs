// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;
use crate::core::mcp_ownership::test_support::write_settings;

#[test]
fn enabled_false_when_settings_absent() {
    let scratch = ScratchDir::new("mootx01-enabled-1");
    let home = scratch.path().to_path_buf();
    std::fs::create_dir_all(&home).unwrap();
    assert!(!is_plugin_enabled("mootx01@mootx01", &home));
}

#[test]
fn enabled_false_when_key_absent() {
    let scratch = ScratchDir::new("mootx01-enabled-2");
    let home = scratch.path().to_path_buf();
    write_settings(&home, r#"{"editorMode":"vim"}"#);
    assert!(!is_plugin_enabled("mootx01@mootx01", &home));
}

#[test]
fn enabled_false_when_explicitly_disabled() {
    let scratch = ScratchDir::new("mootx01-enabled-3");
    let home = scratch.path().to_path_buf();
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":false}}"#);
    assert!(!is_plugin_enabled("mootx01@mootx01", &home));
}

#[test]
fn enabled_false_when_malformed() {
    let scratch = ScratchDir::new("mootx01-enabled-4");
    let home = scratch.path().to_path_buf();
    write_settings(&home, "not json at all {{{");
    assert!(!is_plugin_enabled("mootx01@mootx01", &home));
}

#[test]
fn enabled_true_when_enabled() {
    let scratch = ScratchDir::new("mootx01-enabled-5");
    let home = scratch.path().to_path_buf();
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true,"startup-advisor@awesome-skills":true}}"#);
    assert!(is_plugin_enabled("mootx01@mootx01", &home));
}
