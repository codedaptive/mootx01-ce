//! Merges the mootx01 entry into Hermes' shared YAML.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_hermes_text::read_hermes_text;
use super::replacing_hermes_block::replacing_hermes_block;

/// Merge the mootx01 entry into Hermes' shared `config.yaml`. Schema verified
/// against the real hermes-agent `cli-config.yaml.example`: a top-level
/// `mcp_servers:` mapping whose HTTP entries carry a `url:` key. Line-based,
/// same discipline as the TOML merge: only our own block is touched, every
/// other line preserved verbatim. Flow style (`mcp_servers: {…}`) is refused
/// rather than risked — a line editor cannot safely extend it.
pub fn merge_into_hermes_yaml(path: &Path, server_name: &str, url: &str) -> Result<(), MergeError> {
    let existing = read_hermes_text(path)?;
    let block = format!("  {server_name}:\n    url: {url}");
    let merged = replacing_hermes_block(path, &existing, server_name, Some(&block))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, merged)?;
    Ok(())
}

#[cfg(test)]
#[path = "merge_into_hermes_yaml_tests.rs"]
mod tests;
