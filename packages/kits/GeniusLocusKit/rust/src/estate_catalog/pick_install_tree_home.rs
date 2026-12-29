use std::ffi::OsStr;
use std::path::PathBuf;

use super::EstateCatalog;

impl EstateCatalog {
    pub(crate) fn pick_install_tree_home(environment_home: Option<&OsStr>, sandboxed: bool, platform_home: Option<PathBuf>) -> Option<PathBuf> {
        environment_home
            .filter(|_| !sandboxed)
            .map(PathBuf::from)
            .filter(|home| home.is_absolute())
            .or_else(|| platform_home.filter(|home| home.is_absolute()))
    }
}
