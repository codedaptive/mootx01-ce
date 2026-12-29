//! `plugin_install_directory`: where plugin depth materialises a host's package.

use std::path::{Path, PathBuf};

use super::{expand_tilde, InstallMapHost};

/// The plugin-depth install directory for `host` (parent of the skill's
/// `skills/` dir + `mootx01-plugin`), without checking existence. Exposed so
/// callers (e.g. `mootx01 upgrade`) can check whether a plugin was
/// previously materialized for this host, to decide whether to
/// rematerialize it after a binary swap (plugin-owned MCP connections — an
/// upgrade alone does not touch this directory or Claude Code's plugin
/// cache unless something asks it to).
pub fn plugin_install_directory(host: &InstallMapHost, home: &Path) -> PathBuf {
    let skill_dest = expand_tilde(&host.skill_user_path, home);
    let plugin_root = skill_dest
        .parent() // mootx01-memory/
        .and_then(|p| p.parent()) // skills/
        .and_then(|p| p.parent()) // host plugin root
        .map(Path::to_path_buf)
        .unwrap_or_else(|| home.to_path_buf());
    // `~/.agents` is the agent-neutral skills root more than one host reads
    // (Codex and GitHub Copilot today). A package directory shared there is
    // overwritten by whichever host materializes last, and the Codex
    // marketplace registration then fails against a tree with no
    // `.codex-plugin/`. Hosts on that root get their own directory, named by
    // host id; every host with a root of its own keeps the plain name.
    let shared_root = plugin_root.file_name().is_some_and(|n| n == ".agents");
    if shared_root {
        plugin_root.join(format!("mootx01-plugin-{}", host.id))
    } else {
        plugin_root.join("mootx01-plugin")
    }
}

#[cfg(test)]
#[path = "plugin_install_directory_tests.rs"]
mod tests;
