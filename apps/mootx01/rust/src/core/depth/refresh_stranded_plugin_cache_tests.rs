// codechi:test rit
use super::*;
use crate::core::depth::test_support::{tmp_home, write_installed_plugins, FakeClaudeCliRunner};

// --- stranded cache refresh ---

#[test]
fn stranded_cache_refresh_invoked_when_installed() {
    let home = tmp_home("stranded-installed");
    write_installed_plugins(&home, "1.0.11");
    let fake = FakeClaudeCliRunner::new(true);
    let line = refresh_stranded_plugin_cache(&home, &fake);
    assert_eq!(fake.invocations(), vec![vec!["plugin".to_string(), "update".to_string(), "mootx01@mootx01".to_string()]]);
    // The success path must tell the user to
    // restart Claude Code — the CLI refreshed the on-disk cache only;
    // a running session keeps the old snapshot until restarted.
    let line = line.expect("success must yield a user-facing line");
    assert!(line.contains("restart Claude Code"), "success line must say restart: {line}");
    assert!(line.contains('✓'));
}

#[test]
fn stranded_cache_stale_under_the_same_version_is_reinstalled() {
    let home = tmp_home("stranded-stale");
    write_installed_plugins(&home, "1.1.0-rc1");
    let package = home.join(".claude").join("mootx01-plugin");
    let cache = home.join(".claude").join("plugins").join("cache/mootx01/mootx01/1.1.0-rc1");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(package.join(".mcp.json"), r#"{"mcpServers":{"memory":{}}}"#).unwrap();
    std::fs::write(cache.join(".mcp.json"), r#"{"mcpServers":{"mootx01":{}}}"#).unwrap();
    let fake = FakeClaudeCliRunner::new(true);
    let line = refresh_stranded_plugin_cache(&home, &fake).unwrap();
    let calls: Vec<Vec<String>> = fake.invocations();
    assert_eq!(calls.len(), 3, "update, then uninstall + install because the cache is stale: {calls:?}");
    assert_eq!(calls[1][1], "uninstall");
    assert_eq!(calls[2][1], "install");
    assert!(line.contains("✓"));
    // A cache that matches the package is left alone after the update call.
    std::fs::write(cache.join(".mcp.json"), r#"{"mcpServers":{"memory":{}}}"#).unwrap();
    let fake = FakeClaudeCliRunner::new(true);
    refresh_stranded_plugin_cache(&home, &fake);
    assert_eq!(fake.invocations().len(), 1);
}

#[test]
fn stranded_cache_rebuild_honours_recorded_enablement() {
    let home = tmp_home("stranded-enablement");
    write_installed_plugins(&home, "1.1.0-rc1");
    let package = home.join(".claude").join("mootx01-plugin");
    let cache = home.join(".claude").join("plugins").join("cache/mootx01/mootx01/1.1.0-rc1");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(package.join(".mcp.json"), r#"{"mcpServers":{"memory":{}}}"#).unwrap();
    std::fs::write(cache.join(".mcp.json"), r#"{"mcpServers":{"mootx01":{}}}"#).unwrap();
    let settings = home.join(".claude").join("settings.json");
    let enabled_state = |settings: &Path| -> Option<bool> {
        let root: serde_json::Value = serde_json::from_slice(&std::fs::read(settings).unwrap()).unwrap();
        root["enabledPlugins"]["mootx01@mootx01"].as_bool()
    };

    // A recorded disable survives the uninstall + install the rebuild runs.
    std::fs::write(
        &settings,
        r#"{"enabledPlugins":{"mootx01@mootx01":false,"other@m":true},"theme":"dark"}"#,
    )
    .unwrap();
    let line = refresh_stranded_plugin_cache(&home, &FakeClaudeCliRunner::new(true)).unwrap();
    assert_eq!(enabled_state(&settings), Some(false), "the recorded disable is put back after the reinstall");
    assert!(line.contains("stays disabled"), "the line says the plugin stayed off: {line}");
    assert!(line.contains("mootx01 install"), "the line names how to turn it back on: {line}");
    let root: serde_json::Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    assert_eq!(root["theme"], "dark", "other settings keys are kept");
    assert_eq!(root["enabledPlugins"]["other@m"], true, "other plugins are kept");

    // No recorded disable: the rebuild's install stands and the line is the plain success.
    std::fs::write(cache.join(".mcp.json"), r#"{"mcpServers":{"mootx01":{}}}"#).unwrap();
    std::fs::write(&settings, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#).unwrap();
    let plain = refresh_stranded_plugin_cache(&home, &FakeClaudeCliRunner::new(true)).unwrap();
    assert_eq!(enabled_state(&settings), Some(true), "an enabled plugin is left enabled");
    assert!(!plain.contains("stays disabled"));
}

#[test]
fn stranded_cache_refresh_noop_when_not_installed() {
    let home = tmp_home("stranded-absent");
    let fake = FakeClaudeCliRunner::new(true);
    let line = refresh_stranded_plugin_cache(&home, &fake);
    assert!(fake.invocations().is_empty(), "no stale cache to refresh when the plugin was never installed");
    assert!(line.is_none(), "nothing to say when the plugin was never installed");
}

#[test]
fn stranded_cache_refresh_failure_yields_instruction() {
    let home = tmp_home("stranded-fail-msg");
    write_installed_plugins(&home, "1.0.11");
    let fake = FakeClaudeCliRunner::new(false);
    let line = refresh_stranded_plugin_cache(&home, &fake)
        .expect("failure must yield a user-facing line");
    assert!(
        line.contains("claude plugin update mootx01@mootx01"),
        "failure line must name the exact command: {line}"
    );
    assert!(line.contains("restart Claude Code"));
}
