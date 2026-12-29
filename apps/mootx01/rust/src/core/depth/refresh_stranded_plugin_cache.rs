//! `refresh_stranded_plugin_cache`: refresh Claude Code's cached copy of an installed plugin.

use std::path::{Path, PathBuf};

use super::ClaudeCliRunning;

/// The Claude Code plugin registry id this installer manages.
const CLAUDE_CODE_PLUGIN_ID: &str = "mootx01@mootx01";

/// Claude Code loads plugins from a cache snapshot
/// (`~/.claude/plugins/installed_plugins.json`) that
/// pins `installPath` + `version` at install time — it does NOT re-read the
/// marketplace directory on every launch. Rewriting `~/.claude/mootx01-plugin`
/// (a fresh package, current transport) does nothing to that cache: a user
/// who already has the plugin installed keeps whatever snapshot Claude Code
/// cached — potentially the OLD stdio manifest — no matter how many times
/// `mootx01 install`/`upgrade` rewrites the on-disk package, until something
/// explicitly tells Claude Code to refresh it.
///
/// If the plugin is NOT yet installed, there is no stale cache to refresh —
/// Claude Code discovers and installs fresh (reading the CURRENT package)
/// the next time it loads.
///
/// If it IS already installed, ask the live `claude` CLI to refresh its
/// cached copy (`claude plugin update <id>`, default scope `user`). Never
/// fails the install over this: a missing CLI or a nonzero exit only yields
/// a one-line instruction asking the user to run the refresh themselves,
/// then restart Claude Code.
///
/// Returns the user-facing line the CALLER prints, or None when the plugin
/// was never installed (nothing to say). The success line exists because
/// `claude plugin update` refreshes the ON-DISK cache only — a running
/// Claude Code session keeps the previous plugin snapshot loaded until it
/// is restarted, so the success line tells the user to restart Claude Code.
/// (a silent success would leave the old plugin in use).
/// mirrors the Swift `refreshStrandedPluginCache`. Returning the message
/// keeps the line unit-testable via the fake runner.
pub(super) fn refresh_stranded_plugin_cache(
    home: &Path,
    claude_cli: &dyn ClaudeCliRunning,
) -> Option<String> {
    let Some(entry) = crate::core::mcp_ownership::installed_entry(CLAUDE_CODE_PLUGIN_ID, home) else {
        return None;
    };
    if !claude_cli.run(&["plugin", "update", CLAUDE_CODE_PLUGIN_ID]) {
        return Some(format!(
            "  ⓘ Could not refresh the cached mootx01 plugin automatically — run \
             `claude plugin update {CLAUDE_CODE_PLUGIN_ID}` yourself, then restart Claude Code."
        ));
    }
    // `claude plugin update` compares manifest VERSIONS only: a package
    // rewritten under the same version (a changed server key, say) reports "already at the
    // latest version" and leaves the stale cache in place. So compare the
    // cached copy's MCP manifest with the package just materialised, and
    // when they differ reinstall through the CLI, which rebuilds the cache
    // from the current package.
    if cached_manifest_differs(&entry, home) {
        // `claude plugin install` is an activation: it writes
        // `enabledPlugins[id] = true`, and the uninstall before it drops the
        // entry, so a user who deliberately turned the plugin off would come
        // out of a routine upgrade with it on again. Read the recorded
        // decision first and put it back after the rebuild; the cache is
        // fresh either way, and the plugin stays exactly as the user left
        // it. `mootx01 install` is how they turn it back on.
        let recorded_disable =
            crate::core::mcp_ownership::recorded_plugin_disable(CLAUDE_CODE_PLUGIN_ID, home);
        if !(claude_cli.run(&["plugin", "uninstall", CLAUDE_CODE_PLUGIN_ID])
            && claude_cli.run(&["plugin", "install", CLAUDE_CODE_PLUGIN_ID]))
        {
            return Some(format!(
                "  ⓘ The cached mootx01 plugin is stale under the same version — run \
                 `claude plugin uninstall {CLAUDE_CODE_PLUGIN_ID}` then `claude plugin install \
                 {CLAUDE_CODE_PLUGIN_ID}` yourself, then restart Claude Code."
            ));
        }
        if recorded_disable {
            return Some(
                match crate::core::mcp_ownership::write_plugin_enabled(false, CLAUDE_CODE_PLUGIN_ID, home) {
                    Ok(()) => "  ✓ Claude Code plugin cache refreshed; the plugin stays disabled as \
                               your settings record — run `mootx01 install` to turn it back on."
                        .to_string(),
                    Err(err) => format!(
                        "  ⓘ Claude Code plugin cache refreshed, but your recorded disable could not \
                         be restored ({err}) — run `claude plugin disable {CLAUDE_CODE_PLUGIN_ID}` \
                         yourself if you want it to stay off."
                    ),
                },
            );
        }
    }
    Some(
        "  ✓ Claude Code plugin cache refreshed — restart Claude Code (start a new \
         session) to load the updated plugin."
            .to_string(),
    )
}

/// True when the cached plugin copy's `.mcp.json` differs from the package
/// on disk. An unreadable cache reads as different (it must be rebuilt); an
/// unreadable package reads as not different (nothing to compare against).
fn cached_manifest_differs(entry: &serde_json::Value, home: &Path) -> bool {
    let claude_home = home.join(".claude");
    let Some(install_path) = entry.get("installPath").and_then(|v| v.as_str()) else { return false };
    let cache_root = if Path::new(install_path).is_absolute() {
        PathBuf::from(install_path)
    } else {
        claude_home.join("plugins").join(install_path)
    };
    let Ok(package) = std::fs::read(claude_home.join("mootx01-plugin").join(".mcp.json")) else { return false };
    match std::fs::read(cache_root.join(".mcp.json")) {
        Ok(cached) => cached != package,
        Err(_) => true,
    }
}

#[cfg(test)]
#[path = "refresh_stranded_plugin_cache_tests.rs"]
mod tests;
