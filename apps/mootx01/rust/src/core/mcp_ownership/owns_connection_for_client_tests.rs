// codechi:test zit
use super::*;
use crate::core::mcp_ownership::codex_installed_version;
use crate::test_support::ScratchDir;
use crate::core::mcp_ownership::test_support::{write_codex_cache, write_codex_config, write_installed, write_settings, CODEX_ENABLED_CONFIG};

/// Claude Code ownership is the Claude files' installed-and-enabled pair.
/// An empty home owns nothing.
#[test]
fn owns_connection_claude_code_follows_claude_registry() {
    let scratch = ScratchDir::new("mootx01-owned-claude");
    let home = scratch.path().to_path_buf();
    std::fs::create_dir_all(&home).unwrap();
    assert!(!owns_connection_for_client("claude-code", &home));

    write_installed(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    assert!(owns_connection_for_client("claude-code", &home));
}

/// Codex ownership needs the enabled config AND the cache manifest. The
/// config alone reads as not owned, and adding the cache flips it to owned.
#[test]
fn owns_connection_codex_requires_config_and_cache_manifest() {
    let scratch = ScratchDir::new("mootx01-owned-codex");
    let home = scratch.path().to_path_buf();
    write_codex_config(&home, CODEX_ENABLED_CONFIG);
    assert!(!owns_codex_connection("mootx01@mootx01", &home));
    assert!(!owns_connection_for_client("codex", &home));

    write_codex_cache(&home, "1.0.15");
    assert!(owns_codex_connection("mootx01@mootx01", &home));
    assert!(owns_connection_for_client("codex", &home));
}

/// A disabled Codex plugin does not own the connection even with a cached manifest.
#[test]
fn owns_connection_codex_false_when_config_disabled_with_cache_manifest() {
    let scratch = ScratchDir::new("mootx01-owned-codex-disabled");
    let home = scratch.path().to_path_buf();
    write_codex_config(&home, "[plugins.\"mootx01@mootx01\"]\nenabled = false\n");
    write_codex_cache(&home, "1.0.15");
    assert_eq!(codex_installed_version("mootx01@mootx01", &home).as_deref(), Some("1.0.15"), "control: the cached manifest must be live");
    assert!(!owns_connection_for_client("codex", &home), "disabled Codex plugin must not own the connection");
}

/// A client outside the table is never owned, even when both plugins'
/// files are present and enabled. The control asserts show the fixtures
/// are live, so the false comes from the table and not from missing files.
#[test]
fn owns_connection_unmapped_client_is_false_with_both_registries() {
    let scratch = ScratchDir::new("mootx01-owned-cursor");
    let home = scratch.path().to_path_buf();
    write_installed(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    write_codex_config(&home, CODEX_ENABLED_CONFIG);
    write_codex_cache(&home, "1.0.15");
    assert!(owns_connection_for_client("claude-code", &home), "control: claude fixtures must be live");
    assert!(owns_connection_for_client("codex", &home), "control: codex fixtures must be live");
    assert!(!owns_connection_for_client("cursor", &home));
}

/// Each client's ownership reads only its own files. Codex files do not
/// own claude-code, and Claude files do not own codex. Each home asserts
/// its own client is owned first, so the false results are not vacuous.
#[test]
fn owns_connection_rejects_other_hosts_fixtures() {
    let claude_only = ScratchDir::new("mootx01-owned-cross-claude");
    let claude_home = claude_only.path().to_path_buf();
    write_installed(&claude_home, "mootx01@mootx01");
    write_settings(&claude_home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    assert!(owns_connection_for_client("claude-code", &claude_home), "control: claude fixtures must be live");
    assert!(!owns_connection_for_client("codex", &claude_home));

    let codex_only = ScratchDir::new("mootx01-owned-cross-codex");
    let codex_home = codex_only.path().to_path_buf();
    write_codex_config(&codex_home, CODEX_ENABLED_CONFIG);
    write_codex_cache(&codex_home, "1.0.15");
    assert!(owns_connection_for_client("codex", &codex_home), "control: codex fixtures must be live");
    assert!(!owns_connection_for_client("claude-code", &codex_home));
}
