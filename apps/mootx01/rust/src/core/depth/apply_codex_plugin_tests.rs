// codechi:test rit
use super::*;
use crate::core::depth::{plugin_install_directory, InstallBundle};
use crate::core::depth::test_support::{codex_current_registry, codex_test_home, FakeCodexCli};

#[test]
fn codex_install_registers_local_embedded_plugin() {
    let home = codex_test_home();
    let registry = codex_current_registry();
    let cli = FakeCodexCli::new(vec![Some("{}"), Some("{}"), Some(&registry)]);
    let result = apply_codex_plugin(&home, false, false, &cli).unwrap();
    let Some(DepthOutcome::Plugin(path)) = result else { panic!("expected plugin"); };
    let calls = cli.calls.borrow();
    assert_eq!(calls[0], vec!["plugin", "marketplace", "add", &path]);
    assert_eq!(calls[1], vec!["plugin", "add", "mootx01@mootx01"]);
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(
        Path::new(&path).join(".codex-plugin/marketplace.json")).unwrap()).unwrap();
    assert_eq!(manifest["plugins"][0]["source"], "./");
    assert!(Path::new(&path).join(".codex-plugin/plugin.json").is_file());
}

#[test]
fn codex_upgrade_uses_registry_not_materialized_directory() {
    for reply in [Some(r#"{"installed":[]}"#),
        Some(r#"{"installed":[{"pluginId":"mootx01@mootx01","installed":true,"enabled":false}]}"#),
        Some("malformed"), None] {
        let home = codex_test_home();
        let bundle = InstallBundle::embedded();
        let dir = plugin_install_directory(bundle.host("codex").unwrap(), &home);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("marker"), "untouched").unwrap();
        let cli = FakeCodexCli::new(vec![reply]);
        assert!(apply_codex_plugin(&home, false, true, &cli).unwrap().is_none());
        assert_eq!(std::fs::read_to_string(dir.join("marker")).unwrap(), "untouched");
        assert_eq!(cli.calls.borrow().len(), 1);
        assert!(!dir.join(".codex-plugin/plugin.json").exists());
    }
}
#[test]
fn codex_upgrade_refreshes_installed_plugin_without_loose_directory() {
    let home = codex_test_home();
    let registry = codex_current_registry();
    let cli = FakeCodexCli::new(vec![Some(&registry), Some("{}"), Some("{}"), Some(&registry)]);
    assert!(matches!(apply_codex_plugin(&home, false, true, &cli).unwrap(), Some(DepthOutcome::Plugin(_))));
    assert_eq!(cli.calls.borrow().len(), 4);
}
#[test]
fn codex_cleanup_preserves_foreign_and_removes_only_managed_http() {
    for (body, removed) in [
        ("url = \"http://127.0.0.1:4242\"\n", true),
        ("url = \"http://127.0.0.1:4243\"\n", false),
        ("url = \"http://127.0.0.1:4242\"\nenabled = false\n", false),
        ("url = \"http://127.0.0.1:4242\"\n[mcp_servers.mootx01.env]\nA = \"B\"\n", false),
    ] {
        let home = codex_test_home();
        std::fs::create_dir_all(home.join(".codex")).unwrap();
        let path = home.join(".codex/config.toml");
        let original = format!("model = \"test\"\n[mcp_servers.mootx01]\n{body}[other]\nx = true\n");
        std::fs::write(&path, &original).unwrap();
        cleanup_codex_default_direct_entry(&home).unwrap();
        let actual = std::fs::read_to_string(path).unwrap();
        assert_eq!(!actual.contains("[mcp_servers.mootx01]"), removed);
        if !removed { assert_eq!(actual, original); }
        assert!(actual.contains("[other]\nx = true"));
    }
}

/// CRLF twin of the managed-entry arm of
/// `codex_cleanup_preserves_foreign_and_removes_only_managed_http`. The
/// plugin table is enabled and the managed default HTTP table is dropped.
/// The surviving `[other]` table keeps its CRLF bytes. Swift's
/// `cleanupRedundantCodexDirectEntry` must leave the same bytes.
#[test]
fn codex_cleanup_removes_crlf_managed_entry() {
    let home = codex_test_home();
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    let path = home.join(".codex/config.toml");
    std::fs::write(
        &path,
        "model = \"test\"\r\n[plugins.\"mootx01@mootx01\"]\r\nenabled = true\r\n[mcp_servers.mootx01]\r\nurl = \"http://127.0.0.1:4242\"\r\n[other]\r\nx = true\r\n",
    )
    .unwrap();
    cleanup_codex_default_direct_entry(&home).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "model = \"test\"\r\n[plugins.\"mootx01@mootx01\"]\r\nenabled = true\r\n[other]\r\nx = true\r\n"
    );
}

#[test]
fn codex_readback_failure_preserves_direct_connection() {
    let home = codex_test_home();
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    let path = home.join(".codex/config.toml");
    let original = "[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:4242\"\n";
    std::fs::write(&path, original).unwrap();
    let cli = FakeCodexCli::new(vec![Some("{}"), Some("{}"), Some(r#"{"installed":[]}"#)]);
    assert!(matches!(apply_codex_plugin(&home, false, false, &cli).unwrap(),
        Some(DepthOutcome::PluginFellBackToSkills(_, _))));
    assert_eq!(std::fs::read_to_string(path).unwrap(), original);
    assert_eq!(cli.calls.borrow().len(), 3);
}

#[test]
fn codex_registration_failure_writes_fallback_skill_and_stops_sequence() {
    let home = codex_test_home();
    let cli = FakeCodexCli::new(vec![None]);
    let Some(DepthOutcome::PluginFellBackToSkills(path, _)) =
        apply_codex_plugin(&home, false, false, &cli).unwrap() else { panic!("expected skill fallback"); };
    assert!(Path::new(&path).is_file());
    assert_eq!(cli.calls.borrow().len(), 1);
    assert!(!codex_cli_home_matches(&home));
}
