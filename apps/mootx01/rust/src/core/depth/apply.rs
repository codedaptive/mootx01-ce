//! `apply`: apply the requested depth to one client, and the Mode 3 package install it runs.

use std::path::Path;

use super::backup_existing::backup_existing;
use super::inject_vault_env::inject_vault_env;
use super::refresh_stranded_plugin_cache::refresh_stranded_plugin_cache;
use super::write_skill::write_skill;
use super::{plugin_install_directory, ClaudeCliRunning, DepthOutcome, InstallBundle, InstallDepth, InstallMapHost};

/// Apply the requested depth to one client. `Server` is a no-op (MCP wiring
/// already happened in the caller's Mode-1 path); `Skills`/`Plugin` add the
/// payload. Backs up an existing file/dir first (§4.2). Returns what was
/// actually achieved.
///
/// `vault_off` — when true, `MOOTX01_VAULT=0` is injected into the `env`
/// block of any command/stdio-shaped MCP entry written by the plugin
/// installer (the proxy-bridge fallback for a host whose schema cannot
/// express HTTP — see `inject_vault_env`'s doc comment.
/// HTTP-shaped entries are never touched: the resident daemon
/// already carries `MOOTX01_VAULT` in its own systemd/Task-Scheduler
/// environment (wired independently at daemon-registration time in
/// `core::service`), and client-side env on an HTTP entry is inert. When
/// false (default / vault-on) the env block is absent, which the server
/// interprets as vault-on (absent MOOTX01_VAULT means vault
/// enabled).
///
/// `claude_cli` — injectable seam for the `claude plugin update`
/// stranded-cache refresh. Pass
/// `&ProcessClaudeCliRunner` in production; tests inject a fake.
pub fn apply(
    client_id: &str,
    depth: InstallDepth,
    home: &Path,
    vault_off: bool,
    claude_cli: &dyn ClaudeCliRunning,
) -> std::io::Result<DepthOutcome> {
    if depth == InstallDepth::Server {
        return Ok(DepthOutcome::Server);
    }
    let bundle = InstallBundle::embedded();
    let Some(host) = bundle.host(client_id) else {
        // MCP-only client — degrade to server.
        return Ok(DepthOutcome::Server);
    };

    match depth {
        InstallDepth::Server => Ok(DepthOutcome::Server),
        InstallDepth::Skills => write_skill(host, bundle, home),
        InstallDepth::Plugin => {
            if host.supports_plugin() {
                install_plugin(host, home, vault_off, claude_cli)
            } else {
                // §4.4 ceiling: fall back to skills and report it.
                match write_skill(host, bundle, home)? {
                    DepthOutcome::Skills(path) => Ok(DepthOutcome::PluginFellBackToSkills(
                        path,
                        host.fallback_reason().to_string(),
                    )),
                    other => Ok(other),
                }
            }
        }
    }
}

/// Mode 3: materialise the host's pre-generated package tree from the embedded
/// bundle into the host's plugin root (parent of the skill's `skills/` dir).
///
/// When `vault_off` is true, every command/stdio-shaped MCP entry in the
/// package (the proxy-bridge fallback — see `inject_vault_env`) has
/// `env.MOOTX01_VAULT=0` injected before being written. HTTP-shaped entries,
/// skills files, and plugin-metadata files (plugin.json without an
/// mcpServers block) are written verbatim.
///
/// Claude Code loads plugins from a cache snapshot. After materializing the
/// package, this also refreshes Claude Code's own
/// plugin cache if it was already installed — see
/// `refresh_stranded_plugin_cache`.
fn install_plugin(
    host: &InstallMapHost,
    home: &Path,
    vault_off: bool,
    claude_cli: &dyn ClaudeCliRunning,
) -> std::io::Result<DepthOutcome> {
    let bundle = InstallBundle::embedded();
    let files = bundle.package_files(&host.id);
    if files.is_empty() {
        // No embedded package — fall back to skills.
        return match write_skill(host, bundle, home)? {
            DepthOutcome::Skills(path) => Ok(DepthOutcome::PluginFellBackToSkills(
                path,
                "no embedded package for host; wrote skill only".to_string(),
            )),
            other => Ok(other),
        };
    }
    let dest = plugin_install_directory(host, home);
    // Back up an existing plugin directory, then replace it.
    if dest.exists() {
        backup_existing(&dest)?;
        std::fs::remove_dir_all(&dest)?;
    }
    std::fs::create_dir_all(&dest)?;
    for (rel, contents) in &files {
        let file = dest.join(rel);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // When vault-off, patch any command/stdio-shaped MCP entry — HTTP
        // entries are skipped: the resident daemon already
        // carries the vault posture in its own service-manager environment,
        // and client-side env on an HTTP entry is inert.
        let out = if vault_off {
            inject_vault_env(rel, contents)
        } else {
            contents.clone()
        };
        std::fs::write(&file, out)?;
    }

    // Claude Code's plugin cache
    // (~/.claude/plugins/installed_plugins.json) pins installPath + version
    // at install time and is never refreshed by rewriting this directory —
    // ask the live CLI to refresh it if the plugin was already installed.
    if host.id == "claude-code" {
        if let Some(line) = refresh_stranded_plugin_cache(home, claude_cli) {
            println!("{line}");
        }
    }

    Ok(DepthOutcome::Plugin(dest.display().to_string()))
}

#[cfg(test)]
#[path = "apply_tests.rs"]
mod tests;
