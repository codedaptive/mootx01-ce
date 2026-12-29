use std::fs;
use std::path::{Path, PathBuf};

use super::{place_ort_lib, set_ort_library, OrtLibraryOutcome, LIBRARY_FILE_NAME};

pub fn converge_ort_library(archive_root: Option<&Path>, share_root: &Path, settings_dir: &Path)
    -> Result<Option<OrtLibraryOutcome>, String> {
    let Some(archive_lib) = archive_root.map(|a| a.join("lib")).filter(|lib| lib.is_dir()) else { return Ok(None) };
    let target = share_root.join("lib");
    place_ort_lib(&archive_lib, &target)?;
    let library = target.join(LIBRARY_FILE_NAME);
    let canonical_target = canonical(&target)?;
    let canonical_library = canonical(&library)?;
    if !canonical_library.starts_with(&canonical_target) {
        return Err(format!(
            "{} resolves to {}, outside {}",
            library.display(),
            canonical_library.display(),
            target.display()
        ));
    }
    set_ort_library(settings_dir, &library).map(Some)
}

fn canonical(path: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(path).map_err(|e| format!("{} could not be resolved: {e}", path.display()))
}
