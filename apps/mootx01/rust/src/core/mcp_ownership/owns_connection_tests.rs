// codechi:test zit
use super::*;
use crate::test_support::ScratchDir;
use crate::core::mcp_ownership::test_support::{write_installed, write_settings};

#[test]
fn owns_connection_false_when_installed_but_disabled() {
    let scratch = ScratchDir::new("mootx01-owns-1");
    let home = scratch.path().to_path_buf();
    write_installed(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":false}}"#);
    assert!(is_plugin_installed("mootx01@mootx01", &home));
    assert!(!owns_connection("mootx01@mootx01", &home));
}

#[test]
fn owns_connection_false_when_settings_absent_fail_closed() {
    let scratch = ScratchDir::new("mootx01-owns-2");
    let home = scratch.path().to_path_buf();
    write_installed(&home, "mootx01@mootx01");
    assert!(!owns_connection("mootx01@mootx01", &home));
}

#[test]
fn owns_connection_true_when_installed_and_enabled() {
    let scratch = ScratchDir::new("mootx01-owns-3");
    let home = scratch.path().to_path_buf();
    write_installed(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    assert!(owns_connection("mootx01@mootx01", &home));
}

#[test]
fn owns_connection_false_when_enabled_but_never_installed() {
    let scratch = ScratchDir::new("mootx01-owns-4");
    let home = scratch.path().to_path_buf();
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    assert!(!owns_connection("mootx01@mootx01", &home));
}
