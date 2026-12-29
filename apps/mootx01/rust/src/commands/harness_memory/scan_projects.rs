use super::*;
use std::collections::BTreeMap;

pub(super) fn scan_projects(claude_dir: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    let mut result = BTreeMap::new();
    let Ok(project_dirs) = fs::read_dir(claude_dir.join("projects")) else {
        return result;
    };
    for entry in project_dirs.flatten() {
        let slug = entry.file_name().to_string_lossy().into_owned();
        if slug.starts_with('.') || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Ok(files) = fs::read_dir(project_memory_dir(claude_dir, entry.file_name())) else {
            continue;
        };
        let mut valid: Vec<PathBuf> = files
            .flatten()
            .filter(|f| !is_hidden_or_traversal(&f.file_name().to_string_lossy()))
            .map(|f| f.path())
            .collect();
        if valid.is_empty() {
            continue;
        }
        valid.sort();
        result.insert(slug, valid);
    }
    result
}
