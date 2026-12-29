use super::*;

// Codex direct-entry cleanup: not used by production registration, which verifies the live Codex registry instead.

/// Core logic for the Codex direct-entry cleanup, with an injected home
/// directory for testability. The plugin wiring is sufficient; keeping both
/// opens a second connection under the same `mootx01` key. A
/// `.mootx01-backup` copy is made before the removal. Idempotent: absent
/// file or absent table are both silent no-ops.
#[cfg(test)]
pub(super) fn remove_redundant_codex_direct_entry_from(home: &std::path::Path) {
    let config_path = join_rel(home, ".codex/config.toml");
    if !config_path.exists() {
        return;
    }

    // Plugin must own the Codex connection before we touch anything. An
    // enabled-but-not-installed entry is stale config; installed-but-not-enabled
    // means the plugin is inactive and the direct entry is the live connection.
    if !crate::core::mcp_ownership::owns_codex_connection("mootx01@mootx01", home) {
        return;
    }

    // Fast path: nothing to remove if the table is absent.
    let content = match std::fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(_) => return,
    };
    if !content.lines().any(|l| l.trim() == "[mcp_servers.mootx01]") {
        return;
    }

    // Backup before mutating. Fail closed: if the backup cannot be written,
    // leave the config untouched rather than mutating without a recovery copy.
    let backup_path = join_rel(home, ".codex/config.toml.mootx01-backup");
    if let Err(e) = std::fs::copy(&config_path, &backup_path) {
        println!("  ! Could not back up Codex config before cleanup: {e}");
        return;
    }

    match crate::core::merge::remove_from_toml_config(&config_path, "mootx01") {
        Ok(true) => {
            println!(
                "  ✓ Removed redundant direct MCP entry from Codex config (plugin owns connection)."
            );
        }
        // Ok(false) means the table was absent — should not happen given the
        // check above, but safe to ignore (idempotent by design).
        Ok(false) => {}
        Err(e) => {
            println!("  ! Could not clean Codex config: {e}");
        }
    }
}
