// codechi:test zit
use super::super::*;
use super::support::*;
use crate::core::mcp_ownership;

// four-state matrix (plugin present/absent × prior direct
// entry present/absent) + the non-default-entry-survives guarantee.
// SAFETY: every test uses a
// temp-dir sandbox home; never the real ~/.claude.

#[test]
fn state1_no_plugin_no_prior_entry_normal_install_wires() {
    let home = plugin_test_home("s1");
    let client = claude_code_client();
    assert!(!mcp_ownership::is_plugin_installed("mootx01@mootx01", &home));
    install_one(&client, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .unwrap();
    assert!(read_direct_entry(&client, &home).is_some());
}

#[test]
fn state2_no_plugin_prior_entry_present_rewires_in_place() {
    let home = plugin_test_home("s2");
    let client = claude_code_client();
    install_one(&client, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .unwrap();
    assert!(!mcp_ownership::is_plugin_installed("mootx01@mootx01", &home));
    install_one(&client, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .unwrap();
    assert!(read_direct_entry(&client, &home).is_some());
}

#[test]
fn state3_plugin_present_no_prior_entry_dedupe_is_noop() {
    let home = plugin_test_home("s3");
    let client = claude_code_client();
    write_installed_plugins(&home, "mootx01@mootx01");
    assert!(mcp_ownership::is_plugin_installed("mootx01@mootx01", &home));
    let outcome = dedupe_one(&client, &home, Location::Global).unwrap();
    assert_eq!(outcome, merge::JsonOwnershipOutcome::NotPresent);
    assert!(read_direct_entry(&client, &home).is_none());
}

#[test]
fn state4_plugin_present_prior_ours_default_entry_removed() {
    let home = plugin_test_home("s4");
    let client = claude_code_client();
    install_one(&client, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .unwrap();
    assert!(read_direct_entry(&client, &home).is_some());
    write_installed_plugins(&home, "mootx01@mootx01");
    let outcome = dedupe_one(&client, &home, Location::Global).unwrap();
    assert_eq!(outcome, merge::JsonOwnershipOutcome::Removed);
    assert!(read_direct_entry(&client, &home).is_none());
}

// Exercise the ownership decision install::run calls, including the daemon
// mode: absent or disabled plugins keep direct wiring; enabled plugins skip it.

#[test]
fn absent_plugin_falls_back_to_direct_wiring() {
    let home = plugin_test_home("absent");
    let client = claude_code_client();
    assert!(
        !should_skip_direct_wiring(client.id, &home, false),
        "absent Claude Code plugin must not skip direct wiring"
    );
    install_one(&client, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .unwrap();
    assert!(read_direct_entry(&client, &home).is_some());
}

#[test]
fn disabled_plugin_falls_back_to_direct_wiring() {
    let home = plugin_test_home("disabled");
    let client = claude_code_client();
    write_installed_plugins(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":false}}"#);

    assert!(
        !should_skip_direct_wiring(client.id, &home, false),
        "disabled Claude Code plugin must not skip direct wiring"
    );
    install_one(&client, &home, "/usr/local/bin/mootx01", "http://127.0.0.1:4242", Location::Global)
        .unwrap();
    assert!(
        read_direct_entry(&client, &home).is_some(),
        "disabled plugin must not block direct wiring — the client would otherwise have no connection"
    );
}

#[test]
fn enabled_plugin_skips_direct_wiring_as_shipped() {
    let home = plugin_test_home("enabled");
    let client = claude_code_client();
    write_installed_plugins(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);

    assert!(
        should_skip_direct_wiring(client.id, &home, false),
        "installed and enabled Claude Code plugin must skip direct wiring"
    );
    // Matches install::run's skip branch: no install_one call.
    assert!(
        read_direct_entry(&client, &home).is_none(),
        "enabled plugin must skip direct wiring — no competing entry written"
    );
}

#[test]
fn no_daemon_keeps_direct_wiring_with_enabled_plugin() {
    let home = plugin_test_home("enabled-no-daemon");
    write_installed_plugins(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    assert!(
        !should_skip_direct_wiring("claude-code", &home, true),
        "--no-daemon must keep direct stdio wiring even with an enabled Claude Code plugin"
    );
}

#[test]
fn codex_enabled_config_without_cache_keeps_direct_wiring() {
    let home = plugin_test_home("codex-no-cache");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::write(
        home.join(".codex/config.toml"),
        "[plugins.\"mootx01@mootx01\"]\nenabled = true\n",
    )
    .unwrap();
    assert!(
        !should_skip_direct_wiring("codex", &home, false),
        "enabled Codex config without a cached manifest must not skip direct wiring"
    );
}

#[test]
fn codex_owned_plugin_skips_direct_wiring() {
    let home = plugin_test_home("codex-owned");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::write(
        home.join(".codex/config.toml"),
        "[plugins.\"mootx01@mootx01\"]\nenabled = true\n",
    )
    .unwrap();
    let manifest_dir = home.join(
        ".codex/plugins/cache/mootx01/mootx01/1.1.0-beta-19/.codex-plugin",
    );
    std::fs::create_dir_all(&manifest_dir).unwrap();
    std::fs::write(
        manifest_dir.join("plugin.json"),
        serde_json::json!({"name": "mootx01", "version": "1.1.0-beta-19"}).to_string(),
    )
    .unwrap();
    assert!(
        should_skip_direct_wiring("codex", &home, false),
        "installed and enabled Codex plugin must skip direct wiring"
    );
    assert!(
        !should_skip_direct_wiring("codex", &home, true),
        "--no-daemon must keep direct stdio wiring even with an owned Codex plugin"
    );
}
