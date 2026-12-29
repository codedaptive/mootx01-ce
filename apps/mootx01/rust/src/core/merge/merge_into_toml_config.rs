//! Merges the mootx01 table into a TOML config (byte-for-byte port of Swift mergeIntoTOMLConfig).

use std::path::Path;

use crate::core::clients::McpClient;

use super::merge_error::MergeError;
use super::read_toml_text::read_toml_text;
use super::replacing_toml_table::replacing_toml_table;
use super::toml_basic_string::toml_basic_string;

pub fn merge_into_toml_config(
    path: &Path,
    client: &McpClient,
    server_name: &str,
    binary_path: &str,
    daemon_url: &str,
) -> Result<(), MergeError> {
    let header = format!("[mcp_servers.{server_name}]");
    let mut block = vec![header.clone()];
    if client.supports_local_http {
        block.push(format!("url = {}", toml_basic_string(daemon_url)));
    } else if client.use_proxy_bridge {
        block.push(format!("command = {}", toml_basic_string(binary_path)));
        block.push("args = [\"proxy\"]".to_string());
    } else {
        block.push(format!("command = {}", toml_basic_string(binary_path)));
        block.push("args = []".to_string());
    }
    let new_table = block.join("\n");

    let existing = read_toml_text(path)?;
    let merged = replacing_toml_table(&existing, &header, &new_table);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, merged)?;
    Ok(())
}

#[cfg(test)]
#[path = "merge_into_toml_config_tests.rs"]
mod tests;
