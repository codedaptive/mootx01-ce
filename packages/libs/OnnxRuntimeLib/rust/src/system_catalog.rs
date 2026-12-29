use std::path::Path;

use crate::provider_catalog::ProviderCatalog;
use crate::win_ml_library_name::WIN_ML_LIBRARY_NAME;

pub(crate) fn system_catalog(library_dir: &Path) -> Option<Box<dyn ProviderCatalog>> {
    open_catalog(&library_dir.join(WIN_ML_LIBRARY_NAME))
}

#[cfg(windows)]
fn open_catalog(dll: &Path) -> Option<Box<dyn ProviderCatalog>> {
    crate::win_ml_catalog::WinMlCatalog::open(dll).ok().map(|catalog| Box::new(catalog) as Box<dyn ProviderCatalog>)
}

#[cfg(not(windows))]
fn open_catalog(_: &Path) -> Option<Box<dyn ProviderCatalog>> {
    None
}
