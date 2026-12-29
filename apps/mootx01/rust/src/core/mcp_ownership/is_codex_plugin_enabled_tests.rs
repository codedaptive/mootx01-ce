// codechi:test zit
use super::*;
use crate::core::mcp_ownership::{codex_installed_version, owns_codex_connection};
use crate::test_support::ScratchDir;
use serde_json::json;
use crate::core::mcp_ownership::test_support::{write_codex_config, CODEX_ENABLED_CONFIG};

/// Mirrors Swift's CodexMemoryTests.codexPluginDetector: shared marketplaces
/// may cache only the Claude discovery manifest, which must prove both
/// ownership and the installed version just like a native Codex manifest.
#[test]
fn codex_plugin_detector() {
    let scratch = ScratchDir::new("mootx01-codex-plugin-detector");
    let home = scratch.path();
    write_codex_config(home, CODEX_ENABLED_CONFIG);
    assert!(is_codex_plugin_enabled("mootx01@mootx01", home));
    assert!(!owns_codex_connection("mootx01@mootx01", home));

    let manifest_dir = home.join(
        ".codex/plugins/cache/mootx01/mootx01/1.1.0-beta-19/.claude-plugin",
    );
    std::fs::create_dir_all(&manifest_dir).unwrap();
    std::fs::write(
        manifest_dir.join("plugin.json"),
        json!({"name": "mootx01", "version": "1.1.0-beta-19"}).to_string(),
    )
    .unwrap();
    assert!(owns_codex_connection("mootx01@mootx01", home));
    assert_eq!(
        codex_installed_version("mootx01@mootx01", home).as_deref(),
        Some("1.1.0-beta-19")
    );
}

/// A CRLF `config.toml` (the line endings a Windows editor leaves) reads the
/// same as its LF twin: `lines()` strips the `\r` and `trim()` removes it
/// from the header and the value. Swift's `PluginDetector.isCodexPluginEnabled`
/// must agree with this result.
#[test]
fn codex_plugin_enabled_reads_crlf_config() {
    let scratch = ScratchDir::new("mootx01-codex-enabled-crlf");
    let home = scratch.path();
    write_codex_config(home, "[plugins.\"mootx01@mootx01\"]\r\nenabled = true\r\n");
    assert!(is_codex_plugin_enabled("mootx01@mootx01", home));
}

/// A CRLF table with `enabled = false` must not read as enabled.
#[test]
fn codex_plugin_disabled_reads_crlf_config() {
    let scratch = ScratchDir::new("mootx01-codex-disabled-crlf");
    let home = scratch.path();
    write_codex_config(home, "[plugins.\"mootx01@mootx01\"]\r\nenabled = false\r\n");
    assert!(!is_codex_plugin_enabled("mootx01@mootx01", home));
}

/// Mixed line endings, in both orders. Each line's ending is handled on its
/// own, so a CRLF header with an LF `enabled` line and an LF header with a
/// CRLF `enabled` line both read as enabled.
#[test]
fn codex_plugin_enabled_reads_mixed_line_ends() {
    let scratch = ScratchDir::new("mootx01-codex-mixed-eol");
    let home = scratch.path();
    write_codex_config(home, "[plugins.\"mootx01@mootx01\"]\r\nenabled = true\n");
    assert!(is_codex_plugin_enabled("mootx01@mootx01", home), "CRLF header with LF value must read enabled");
    write_codex_config(home, "[plugins.\"mootx01@mootx01\"]\nenabled = true\r\n");
    assert!(is_codex_plugin_enabled("mootx01@mootx01", home), "LF header with CRLF value must read enabled");
}
