//! `apply_codex_plugin`: install the embedded Codex package and register it through the Codex CLI.

use std::path::{Path, PathBuf};

use super::backup_existing::backup_existing;
use super::{
    apply, codex_cli_home_matches, codex_installed_enabled, CodexCliRunning, DepthOutcome, InstallDepth,
    ProcessClaudeCliRunner,
};

fn codex_registered_version(cli: &dyn CodexCliRunning, expected: &str) -> bool {
    let Some(output) = cli.run(&["plugin", "list", "--json"]) else { return false; };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(&output) else { return false; };
    root.get("installed").and_then(|v| v.as_array()).map(|plugins| plugins.iter().any(|p|
        p.get("pluginId").and_then(|v| v.as_str()) == Some("mootx01@mootx01")
        && p.get("installed").and_then(|v| v.as_bool()) == Some(true)
        && p.get("enabled").and_then(|v| v.as_bool()) == Some(true)
        && p.get("version").and_then(|v| v.as_str()) == Some(expected)
    )).unwrap_or(false)
}

/// Remove only the exact HTTP table written by this installer, after verified
/// plugin registration. Extra options, child tables, alternate endpoints and
/// malformed/duplicate tables are preserved for manual inspection.
fn cleanup_codex_default_direct_entry(home: &Path) -> std::io::Result<()> {
    let codex_home = if codex_cli_home_matches(home) {
        std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".codex"))
    } else { home.join(".codex") };
    let path = codex_home.join("config.toml");
    let content = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut in_table = false;
    let mut tables = 0;
    let mut body = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            if line.starts_with("[mcp_servers.mootx01.") { return Ok(()); }
            in_table = line == "[mcp_servers.mootx01]";
            if in_table { tables += 1; }
        } else if in_table && !line.is_empty() && !line.starts_with('#') {
            body.push(line);
        }
    }
    if tables != 1 || body != ["url = \"http://127.0.0.1:4242\""] { return Ok(()); }
    backup_existing(&path)?;
    crate::core::merge::remove_from_toml_config(&path, "mootx01")
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
    Ok(())
}

/// Install the embedded Codex package and register it through Codex's supported
/// CLI. Upgrade only refreshes confirmed installed/enabled plugins; disabled
/// plugins are left untouched because `plugin add` can re-enable them.
pub fn apply_codex_plugin(
    home: &Path,
    vault_off: bool,
    upgrade_only: bool,
    cli: &dyn CodexCliRunning,
) -> std::io::Result<Option<DepthOutcome>> {
    if upgrade_only {
        match codex_installed_enabled(cli) {
            Some(Some(true)) => {},
            Some(Some(false)) => {
                println!("  ⓘ Codex mootx01 plugin is disabled; update deferred to preserve that choice.");
                return Ok(None);
            }
            Some(None) => return Ok(None),
            None => {
                println!("  ⓘ Could not check installed Codex plugins; plugin update skipped.");
                return Ok(None);
            }
        }
    }
    let outcome = apply("codex", InstallDepth::Plugin, home, vault_off, &ProcessClaudeCliRunner)?;
    let DepthOutcome::Plugin(ref path) = outcome else { return Ok(Some(outcome)); };
    let dir = Path::new(path);
    let marketplace_dir = dir.join(".codex-plugin");
    std::fs::create_dir_all(&marketplace_dir)?;
    let marketplace = serde_json::json!({
        "name": "mootx01",
        "owner": {"name": "Codedaptive"},
        "plugins": [{"name": "mootx01", "source": "./"}]
    });
    std::fs::write(marketplace_dir.join("marketplace.json"),
        serde_json::to_vec_pretty(&marketplace)?)?;
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.join(".codex-plugin/plugin.json"))?)?;
    let expected_version = manifest.get("version").and_then(|v| v.as_str())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Codex plugin version missing"))?;
    if cli.run(&["plugin", "marketplace", "add", path]).is_none()
        || cli.run(&["plugin", "add", "mootx01@mootx01"]).is_none()
        || !codex_registered_version(cli, expected_version) {
        println!("  ⓘ Codex plugin files prepared; registration failed. Run `codex plugin marketplace add '{}'` then `codex plugin add mootx01@mootx01`, then restart Codex.", path.replace('\'', "'\\''"));
        let skill = apply("codex", InstallDepth::Skills, home, vault_off, &ProcessClaudeCliRunner)?;
        if let DepthOutcome::Skills(path) = skill {
            return Ok(Some(DepthOutcome::PluginFellBackToSkills(path,
                "Codex CLI registration failed; wrote skill only".to_string())));
        }
    } else {
        if let Err(e) = cleanup_codex_default_direct_entry(home) {
            println!("  ⓘ Codex plugin registered, but direct MCP cleanup failed: {e}");
        }
        println!("  ✓ Codex mootx01 plugin registered — restart Codex to load it.");
    }
    Ok(Some(outcome))
}

#[cfg(test)]
#[path = "apply_codex_plugin_tests.rs"]
mod tests;
