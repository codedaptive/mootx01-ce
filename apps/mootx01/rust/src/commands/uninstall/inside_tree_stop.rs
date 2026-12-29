use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use genius_locus_kit::{EstateCatalog, EstateCatalogError};

use super::external_estate_files;

pub(super) fn inside_tree_stop() -> Option<String> {
    let catalog_path = EstateCatalog::catalog_path();
    if matches!(std::fs::symlink_metadata(&catalog_path), Err(e) if e.kind() == ErrorKind::NotFound) {
        return None;
    }
    let catalog = match EstateCatalog::load() {
        Ok(catalog) => catalog,
        Err(EstateCatalogError::EmptyCatalog { .. }) => return None,
        Err(EstateCatalogError::UnreadableCatalog { detail, .. }) => return Some(unreadable(&catalog_path, &detail)),
        Err(other) => return Some(unreadable(&catalog_path, &other.to_string())),
    };
    let configuration = EstateCatalog::configuration_directory();
    let mut tree: Option<PathBuf> = None;
    let mut lines = String::new();
    for record in catalog.records() {
        let files = crate::commands::replaceable_estate_files::replaceable_estate_files(record);
        for file in external_estate_files(&configuration, &files) {
            if let Err(EstateCatalogError::InsideInstallTree { tree: hit, .. }) = EstateCatalog::refuse_inside_install_tree(&file) {
                tree.get_or_insert(hit);
                lines.push_str(&format!("  {}: {}\n", record.name, file.display()));
            }
        }
    }
    let tree = tree?.display().to_string();
    Some(format!(
        "refused: uninstall removes {tree}, and these registered estates have files inside it:\n{lines}\
         Move each estate's folder outside {tree} and register it at its new path, or delete it with `mootx01 db delete <name>`; then run uninstall again. Nothing was removed."
    ))
}

fn unreadable(catalog_path: &Path, detail: &str) -> String {
    format!("refused: cannot read the estate catalog {}: {detail}. Nothing was removed.", catalog_path.display())
}
