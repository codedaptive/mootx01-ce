use std::fs;
use std::path::Path;
use std::path::PathBuf;

use genius_locus_kit::estate_catalog::EstateCatalog;
use genius_locus_kit::estate_catalog::EstateCatalogError;

pub(crate) struct Scratch {
    pub(crate) dir: PathBuf,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub(crate) fn configuration() -> Scratch {
    let dir = std::env::temp_dir().join(format!("estate-catalog-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let dir = fs::canonicalize(&dir).unwrap();
    EstateCatalog::set_configuration_directory_override(Some(dir.clone()));
    Scratch { dir }
}

pub(crate) struct HomeOverride;

impl Drop for HomeOverride {
    fn drop(&mut self) {
        EstateCatalog::set_install_tree_home_override(None);
    }
}

pub(crate) fn override_home(home: &Path) -> HomeOverride {
    EstateCatalog::set_install_tree_home_override(Some(home.to_path_buf()));
    HomeOverride
}

pub(crate) fn inside(home: &Path, path: &str) -> Result<(), EstateCatalogError> {
    Err(EstateCatalogError::InsideInstallTree { path: home.join(path), tree: home.join(".mootx01") })
}
