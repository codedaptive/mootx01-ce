//! Merges the direct stdio mootx01 entry into Hermes' shared YAML.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_hermes_text::read_hermes_text;
use super::replacing_hermes_block::replacing_hermes_block;

/// Direct-stdio variant for Hermes' shared YAML configuration.
pub fn merge_into_hermes_stdio_yaml(
    path: &Path,
    server_name: &str,
    binary_path: &str,
    vault_off: bool,
) -> Result<(), MergeError> {
    let existing = read_hermes_text(path)?;
    let mut block = format!(
        "  {server_name}:\n    command: {binary_path}\n    args: [\"serve\"]"
    );
    block.push_str("\n    env:\n      MOOTX01_HTTP_PORT: \"\"");
    if vault_off {
        block.push_str("\n      MOOTX01_VAULT: \"0\"");
    }
    let merged = replacing_hermes_block(path, &existing, server_name, Some(&block))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, merged)?;
    Ok(())
}

#[cfg(test)]
#[path = "merge_into_hermes_stdio_yaml_tests.rs"]
mod tests;
