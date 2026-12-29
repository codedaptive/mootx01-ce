//! Removes the mootx01 entry from Hermes' shared YAML.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_hermes_text::read_hermes_text;
use super::replacing_hermes_block::replacing_hermes_block;

/// Remove the mootx01 block from Hermes' `config.yaml`. Absent file or
/// absent entry is a no-op. Returns true when the entry was present. When
/// the removal leaves `mcp_servers:` with no children at all (the section
/// we created on install), the bare section line and its preceding blank
/// separator are dropped too, so install → uninstall restores the original
/// file byte-identically. A section retaining any content — entries or
/// comments — is left untouched.
pub fn remove_from_hermes_yaml(path: &Path, server_name: &str) -> Result<bool, MergeError> {
    if !path.exists() {
        return Ok(false);
    }
    let existing = read_hermes_text(path)?;
    let entry_header = format!("  {server_name}:");
    let present = existing.lines().any(|l| l.trim_end() == entry_header);
    if present {
        let stripped = replacing_hermes_block(path, &existing, server_name, None)?;
        let stripped = dropping_empty_hermes_section(&stripped);
        std::fs::write(path, stripped)?;
    }
    Ok(present)
}

/// Drop a `mcp_servers:` line whose section body is empty (blank lines only
/// up to the next top-level key or EOF), plus one preceding blank separator.
fn dropping_empty_hermes_section(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let Some(idx) = lines.iter().position(|l| {
        l.strip_prefix("mcp_servers:")
            .map(|after| {
                let after = after.trim();
                after.is_empty() || after.starts_with('#')
            })
            .unwrap_or(false)
    }) else {
        return text.to_string();
    };
    // Section body: lines after idx until the next top-level key.
    let mut end = idx + 1;
    while end < lines.len() {
        let l = lines[end];
        if !l.trim().is_empty() && !l.starts_with(' ') {
            break;
        }
        if !l.trim().is_empty() {
            return text.to_string(); // section still has content
        }
        end += 1;
    }
    let mut output: Vec<&str> = Vec::new();
    output.extend_from_slice(&lines[..idx]);
    // Collapse the single blank separator we add when creating the section.
    if output.last().map(|l| l.trim().is_empty()).unwrap_or(false)
        && output
            .iter()
            .rev()
            .nth(1)
            .map(|l| !l.trim().is_empty())
            .unwrap_or(false)
    {
        output.pop();
    }
    output.extend_from_slice(&lines[end..]);
    let mut result = output.join("\n");
    if !result.ends_with('\n') {
        result.push('\n');
    }
    result
}

#[cfg(test)]
#[path = "remove_from_hermes_yaml_tests.rs"]
mod tests;
