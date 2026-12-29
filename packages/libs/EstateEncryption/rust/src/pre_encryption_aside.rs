//! The `.pre-encryption` aside path the orphan guard probes.

use std::path::{Path, PathBuf};

pub fn pre_encryption_aside(path: &Path) -> Option<PathBuf> {
    use std::path::Component;
    if path.as_os_str().is_empty() {
        return None;
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let mut kept: Vec<Component<'_>> = Vec::new();
    for component in absolute.components() {
        if !matches!(component, Component::CurDir) {
            kept.push(component);
        }
    }
    // The last component must be a file name. A root, a prefix, or a trailing `..`
    // names no file, so there is no aside.
    let Some(Component::Normal(last)) = kept.pop() else {
        return None;
    };
    let mut name = last.to_os_string();
    name.push(".pre-encryption");
    let mut aside = PathBuf::new();
    for component in kept {
        aside.push(component.as_os_str());
    }
    aside.push(name);
    Some(aside)
}
