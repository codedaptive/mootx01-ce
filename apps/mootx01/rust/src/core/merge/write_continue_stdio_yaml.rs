//! Writes Continue's per-server YAML for a direct stdio process.

use std::path::Path;

use super::merge_error::MergeError;

/// Write Continue's per-server YAML for a direct stdio process.
pub fn write_continue_stdio_yaml(
    path: &Path,
    binary_path: &str,
    vault_off: bool,
) -> Result<(), MergeError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut yaml = format!("command: {binary_path}\nargs: [\"serve\"]\n");
    yaml.push_str("env:\n  MOOTX01_HTTP_PORT: \"\"\n");
    if vault_off {
        yaml.push_str("  MOOTX01_VAULT: \"0\"\n");
    }
    std::fs::write(path, yaml)?;
    Ok(())
}
