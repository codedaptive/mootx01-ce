use std::path::Path;

use crate::core::depth::{self, InstallDepth, ProcessClaudeCliRunner};

use super::refresh_installed_codex_plugin;

/// Step 3. Rematerialize plugin-depth packages for every host that already
/// has one on disk (never CREATES a plugin-depth install for a host that never
/// had one), and — for Claude Code — refresh its plugin cache the same way
/// `mootx01 install` does (`depth::install_plugin`'s stranded-cache refresh),
/// after refreshing an enabled Codex plugin confirmed by the live registry.
/// Hosts in `skipping` are left alone.
///
/// `vault_off: false` is safe regardless of the original install's vault
/// posture: every plugin-capable host's package is HTTP-shaped, so it has no
/// effect on rematerialization; the vault posture that matters lives in the
/// resident daemon's own service-manager environment, which the routine never
/// rewrites.
pub fn converge_plugin_packages(home: &Path, skipping: &[String]) {
    if !skipping.iter().any(|s| s == "codex") { refresh_installed_codex_plugin(home); }
    let bundle = depth::InstallBundle::embedded();
    for host in bundle.plugin_capable_hosts() {
        if host.id == "codex" || skipping.iter().any(|s| s == &host.id) { continue; }
        let dir = depth::plugin_install_directory(host, home);
        if !dir.exists() { continue; }
        match depth::apply(&host.id, InstallDepth::Plugin, home, false, &ProcessClaudeCliRunner) {
            Ok(_) => println!("  ✓ {}: plugin package rematerialized", host.display_name),
            Err(e) => println!("  ✗ {}: could not rematerialize plugin package: {e}", host.display_name),
        }
    }
}
