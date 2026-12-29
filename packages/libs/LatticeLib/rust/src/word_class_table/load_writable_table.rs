// word_class_table/load_writable_table.rs — load_writable_table, the merged artifact if it is present and valid.

use super::WordClassTable;
use std::path::Path;

/// Attempts to load the WordClassTable from the writable merged artifact at
/// `artifact_path`. Returns `None` if the file does not exist or is malformed,
/// in which case the caller should fall back to the bundled bytes.
pub fn load_writable_table(artifact_path: &Path) -> Option<WordClassTable> {
    // Fail closed on a relative artifact path. The writable artifact always
    // resolves from an absolute per-user data directory (or an explicit
    // LATTICE_POOL_DIR); a relative path means base resolution fell back to the
    // process CWD. This table is loaded with precedence over the bundled one and
    // seeds the process-global classifier, so honouring a CWD-relative path lets
    // anyone who can influence the working directory plant a WordClassTable.json
    // and steer every classification. Bundled bytes are the safe fallback.
    if !artifact_path.is_absolute() {
        return None;
    }
    if !artifact_path.exists() {
        return None;
    }
    let data = std::fs::read(artifact_path).ok()?;
    serde_json::from_slice(&data).ok()
}
