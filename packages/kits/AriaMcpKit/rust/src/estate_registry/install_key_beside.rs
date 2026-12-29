use std::path::Path;

pub(crate) fn install_key_beside(database_path: &Path) -> bool {
    persistence_kit::install_key_path_occupied(estate_key_directory(database_path))
}

pub(crate) fn estate_key_directory(database_path: &Path) -> &Path {
    match database_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}
