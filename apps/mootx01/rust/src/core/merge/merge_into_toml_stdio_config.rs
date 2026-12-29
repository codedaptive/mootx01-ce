//! Merges the direct stdio mootx01 table into a TOML config.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_toml_text::read_toml_text;
use super::replacing_toml_table::replacing_toml_table;
use super::toml_basic_string::toml_basic_string;

pub fn merge_into_toml_stdio_config(
    path: &Path,
    server_name: &str,
    binary_path: &str,
    vault_off: bool,
) -> Result<(), MergeError> {
    let header = format!("[mcp_servers.{server_name}]");
    let mut block = vec![
        header.clone(),
        format!("command = {}", toml_basic_string(binary_path)),
        "args = [\"serve\"]".to_string(),
    ];
    if vault_off {
        block.push(
            "env = { MOOTX01_HTTP_PORT = \"\", MOOTX01_VAULT = \"0\" }".to_string(),
        );
    } else {
        block.push("env = { MOOTX01_HTTP_PORT = \"\" }".to_string());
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
#[path = "merge_into_toml_stdio_config_tests.rs"]
mod tests;
