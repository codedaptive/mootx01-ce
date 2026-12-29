// codechi:test zit
use super::*;

// ── Codex direct-entry cleanup ──────────────────────────────────────

/// Write a minimal Codex config.toml containing the plugin section and an
/// mcp_servers entry, then populate the plugin cache so ownership is
/// detected. Expect the mcp_servers table to be removed and a backup to
/// be created.
#[test]
fn removes_mcp_servers_entry_when_plugin_owns_connection() {
    let home = tmp_codex_home("remove");

    // Seed the config.toml with both the plugin section and the MCP entry.
    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).unwrap();
    let config = codex_dir.join("config.toml");
    std::fs::write(
        &config,
        "[plugins.\"mootx01@mootx01\"]\nenabled = true\n\n[mcp_servers.mootx01]\ncommand = \"mootx01\"\nargs = [\"proxy\"]\n",
    )
    .unwrap();

    // Seed the plugin cache with a version directory and a native manifest.
    let cache_version = codex_dir
        .join("plugins")
        .join("cache")
        .join("mootx01")
        .join("mootx01")
        .join("1.0.0");
    let codex_plugin_dir = cache_version.join(".codex-plugin");
    std::fs::create_dir_all(&codex_plugin_dir).unwrap();
    std::fs::write(codex_plugin_dir.join("plugin.json"), r#"{"version":"1.0.0"}"#).unwrap();

    // Verify ownership is detected.
    assert!(
        crate::core::mcp_ownership::owns_codex_connection("mootx01@mootx01", &home),
        "plugin must own connection"
    );

    remove_redundant_codex_direct_entry_from(&home);

    let after = std::fs::read_to_string(&config).unwrap();
    assert!(
        !after.contains("[mcp_servers.mootx01]"),
        "mcp_servers table must be removed"
    );
    assert!(
        after.contains("[plugins.\"mootx01@mootx01\"]"),
        "plugin section must be preserved"
    );
    let backup = codex_dir.join("config.toml.mootx01-backup");
    assert!(backup.exists(), "backup must be created before removal");
}

/// When the plugin section is absent, `remove_redundant_codex_direct_entry`
/// must leave the config file untouched.
#[test]
fn skips_when_plugin_not_installed() {
    let home = tmp_codex_home("skip-no-plugin");
    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).unwrap();
    let config = codex_dir.join("config.toml");
    std::fs::write(
        &config,
        "[mcp_servers.mootx01]\ncommand = \"mootx01\"\nargs = [\"proxy\"]\n",
    )
    .unwrap();

    remove_redundant_codex_direct_entry_from(&home);

    let after = std::fs::read_to_string(&config).unwrap();
    assert!(
        after.contains("[mcp_servers.mootx01]"),
        "config must be untouched when plugin is absent"
    );
}

/// When config.toml has no `[mcp_servers.mootx01]` table, the function
/// must be a clean no-op even when the plugin is present.
#[test]
fn no_op_when_mcp_table_absent() {
    let home = tmp_codex_home("noop");
    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).unwrap();
    let config = codex_dir.join("config.toml");
    std::fs::write(
        &config,
        "[plugins.\"mootx01@mootx01\"]\nenabled = true\nmodel = \"o3\"\n",
    )
    .unwrap();

    // Seed the plugin cache.
    let cache_version = codex_dir
        .join("plugins")
        .join("cache")
        .join("mootx01")
        .join("mootx01")
        .join("1.0.0");
    let codex_plugin_dir = cache_version.join(".codex-plugin");
    std::fs::create_dir_all(&codex_plugin_dir).unwrap();
    std::fs::write(codex_plugin_dir.join("plugin.json"), r#"{"version":"1.0.0"}"#).unwrap();

    remove_redundant_codex_direct_entry_from(&home);

    let backup = codex_dir.join("config.toml.mootx01-backup");
    assert!(!backup.exists(), "no backup when table was already absent");
}

/// When the backup write fails (backup path is a pre-existing directory,
/// so `fs::copy` cannot overwrite it), the function must leave the
/// config file untouched. Fail-closed: never mutate without a recovery copy.
#[test]
fn leaves_config_untouched_when_backup_fails() {
    let home = tmp_codex_home("backup-fail");
    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).unwrap();
    let config = codex_dir.join("config.toml");
    let original = "[plugins.\"mootx01@mootx01\"]\nenabled = true\n\n[mcp_servers.mootx01]\ncommand = \"mootx01\"\nargs = [\"proxy\"]\n";
    std::fs::write(&config, original).unwrap();

    // Seed the plugin cache.
    let cache_version = codex_dir
        .join("plugins")
        .join("cache")
        .join("mootx01")
        .join("mootx01")
        .join("1.0.0");
    let codex_plugin_dir = cache_version.join(".codex-plugin");
    std::fs::create_dir_all(&codex_plugin_dir).unwrap();
    std::fs::write(codex_plugin_dir.join("plugin.json"), r#"{"version":"1.0.0"}"#).unwrap();

    // Block the backup by placing a DIRECTORY at the backup path —
    // fs::copy cannot overwrite a directory with a file, so the write fails.
    let backup_path = codex_dir.join("config.toml.mootx01-backup");
    std::fs::create_dir_all(&backup_path).unwrap();

    remove_redundant_codex_direct_entry_from(&home);

    // Config must be unchanged — the mcp_servers table stays in place.
    let after = std::fs::read_to_string(&config).unwrap();
    assert_eq!(
        after, original,
        "config must be untouched when backup write fails"
    );
}
