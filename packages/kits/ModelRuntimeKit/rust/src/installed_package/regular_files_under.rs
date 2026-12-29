use std::collections::BTreeSet;
use std::path::Path;

/// Every regular file under `directory`, as package-relative `/`-separated
/// paths. A symlink or another non-regular, non-directory entry is an error.
pub fn regular_files_under(directory: &Path) -> Result<BTreeSet<String>, String> {
    fn walk(root: &Path, relative: &str, found: &mut BTreeSet<String>) -> Result<(), String> {
        let here = if relative.is_empty() { root.to_path_buf() } else { root.join(relative) };
        let entries = std::fs::read_dir(&here).map_err(|_| "model package directory is unreadable".to_string())?;
        for entry in entries {
            let entry = entry.map_err(|_| "model package directory is unreadable".to_string())?;
            let name = entry.file_name().into_string().map_err(|_| "model package holds a non-UTF-8 name".to_string())?;
            let path = if relative.is_empty() { name } else { format!("{relative}/{name}") };
            let kind = entry.file_type().map_err(|_| "model package directory is unreadable".to_string())?;
            if kind.is_symlink() { return Err(format!("model package holds a symlink at {path}")); }
            if kind.is_dir() { walk(root, &path, found)?; }
            else if kind.is_file() { found.insert(path); }
            else { return Err(format!("model package holds a non-regular file at {path}")); }
        }
        Ok(())
    }
    let mut found = BTreeSet::new();
    walk(directory, "", &mut found)?;
    Ok(found)
}
