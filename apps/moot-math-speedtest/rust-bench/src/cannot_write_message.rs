use std::path::Path;

/// Formats an output-write diagnostic with the tool name, path, and error;
/// does not append a newline.
pub fn cannot_write_message(tool: &str, out: &Path, error: &dyn std::fmt::Display) -> String {
    format!("{tool}: cannot write {}: {}", out.display(), error)
}
