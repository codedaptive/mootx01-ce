use super::*;

/// Walk `root` for `.md` files, skipping hidden files and symlinks, sorted by path.
pub fn walk_markdown_files(root: &Path) -> Vec<PathBuf> {
    let mut result = Vec::new();
    walk_md_recursive(root, &mut result);
    result.sort();
    result
}

fn walk_md_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        // Skip hidden files and directories (names starting with '.').
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            walk_md_recursive(&path, out);
        } else if meta.is_file() && name.to_lowercase().ends_with(".md") {
            out.push(path);
        }
    }
}
