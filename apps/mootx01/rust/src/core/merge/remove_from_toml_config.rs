//! Removes the mootx01 table from a TOML config.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_toml_text::read_toml_text;
use super::removing_toml_table_lines::removing_toml_table_lines;

/// Remove the `[mcp_servers.<server>]` table from a TOML config. Absent file
/// is a no-op. Returns true when the table was present.
pub fn remove_from_toml_config(path: &Path, server_name: &str) -> Result<bool, MergeError> {
    if !path.exists() {
        return Ok(false);
    }
    let header = format!("[mcp_servers.{server_name}]");
    let existing = read_toml_text(path)?;
    let present = existing.lines().any(|l| l.trim() == header);
    if present {
        let stripped = removing_toml_table(&existing, &header);
        std::fs::write(path, stripped)?;
    }
    Ok(present)
}

/// `replacing_toml_table` without the append — used by uninstall.
fn removing_toml_table(text: &str, header: &str) -> String {
    let mut output = removing_toml_table_lines(text, header);
    while output
        .last()
        .map(|l| l.trim().is_empty())
        .unwrap_or(false)
    {
        output.pop();
    }
    let mut result = output.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    result
}

#[cfg(test)]
#[path = "remove_from_toml_config_tests.rs"]
mod tests;
