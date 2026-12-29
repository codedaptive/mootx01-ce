use std::path::{Path, PathBuf};

use crate::core::clients::{ConfigFormat, McpClient, PLUGIN_SERVER_NAME, SERVER_NAME};

use super::{merge_into_json_config, strip_bom};
use crate::core::depth::backup_existing;

mod repointed_command_line;
mod repointed_continue_text;
mod repointed_hermes_text;
mod repointed_json_entry;
mod repointed_toml_text;
#[cfg(test)]
mod test_support;

use repointed_continue_text::repointed_continue_text;
use repointed_hermes_text::repointed_hermes_text;
use repointed_json_entry::repointed_json_entry;
use repointed_toml_text::repointed_toml_text;

const OUR_SERVER_NAMES: [&str; 2] = [SERVER_NAME, PLUGIN_SERVER_NAME];

pub(crate) fn repoint_client_entries(clients: &[(McpClient, PathBuf)], old_exe: &Path, new_exe: &Path) -> Vec<String> {
    let (old, new) = (old_exe.display().to_string(), new_exe.display().to_string());
    clients
        .iter()
        .filter(|(_, path)| path.is_file())
        .filter_map(|(client, path)| match repoint_client_file(client, path, &old, &new) {
            Ok(false) => None,
            Ok(true) => Some(format!("  ✓ {}: MCP entry now runs {new}", client.display_name)),
            Err(error) => Some(format!("mootx01 upgrade: warning: {}: {error}", client.display_name)),
        })
        .collect()
}

fn repoint_client_file(client: &McpClient, path: &Path, old: &str, new: &str) -> Result<bool, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let raw = String::from_utf8(bytes).map_err(|_| format!("read {}: not valid UTF-8", path.display()))?;
    let text = strip_bom(&raw);
    if text.trim().is_empty() {
        return Ok(false);
    }
    let repointed = match client.format {
        ConfigFormat::Json => return repoint_json_file(client, path, text, old, new),
        ConfigFormat::Yaml if client.id == "continue" => repointed_continue_text(text, old, new),
        ConfigFormat::Yaml => each_server(text, |current, name| repointed_hermes_text(current, name, old, new)),
        ConfigFormat::Toml => each_server(text, |current, name| repointed_toml_text(current, name, old, new)),
    };
    let Some(repointed) = repointed else { return Ok(false) };
    backup(path)?;
    let bom = &raw[..raw.len() - text.len()];
    std::fs::write(path, format!("{bom}{repointed}")).map_err(|error| format!("write {}: {error}", path.display()))?;
    Ok(true)
}

fn each_server(text: &str, repoint: impl Fn(&str, &str) -> Option<String>) -> Option<String> {
    OUR_SERVER_NAMES.iter().fold(None, |repointed: Option<String>, name| {
        repoint(repointed.as_deref().unwrap_or(text), name).or(repointed)
    })
}

fn repoint_json_file(client: &McpClient, path: &Path, text: &str, old: &str, new: &str) -> Result<bool, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("parse {}: {error}", path.display()))?;
    let servers_key = client.json_servers_key();
    let entries: Vec<(&str, serde_json::Value)> = OUR_SERVER_NAMES
        .iter()
        .filter_map(|name| Some((*name, repointed_json_entry(root.get(servers_key)?.get(*name)?, old, new)?)))
        .collect();
    if entries.is_empty() {
        return Ok(false);
    }
    backup(path)?;
    for (name, entry) in entries {
        merge_into_json_config(path, servers_key, name, entry).map_err(|error| error.to_string())?;
    }
    Ok(true)
}

fn backup(path: &Path) -> Result<(), String> {
    backup_existing(path).map_err(|error| format!("back up {}: {error}", path.display()))
}

#[cfg(test)]
#[path = "repoint_client_entries_tests.rs"]
mod tests;
