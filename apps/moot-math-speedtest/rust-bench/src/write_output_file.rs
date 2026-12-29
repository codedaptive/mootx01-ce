use std::path::Path;

/// Creates the output file's parent directories and writes the contents unchanged,
/// without an atomic replacement.
pub fn write_output_file(out: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, contents)
}
