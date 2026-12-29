//! Writes Continue's per-server YAML.

use std::path::Path;

use super::merge_error::MergeError;

/// Write Continue's per-server YAML. HTTP-capable → streamable-http with the
/// daemon url; otherwise the stdio command entry. Mirrors Swift
/// `installContinue` byte for byte.
pub fn write_continue_yaml(
    path: &Path,
    binary_path: &str,
    http_url: Option<&str>,
) -> Result<(), MergeError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let yaml = match http_url {
        Some(url) => format!("type: streamable-http\nurl: {url}\n"),
        None => format!("command: {binary_path}\nargs: []\n"),
    };
    std::fs::write(path, yaml)?;
    Ok(())
}

#[cfg(test)]
#[path = "write_continue_yaml_tests.rs"]
mod tests;
