// EstateCatalog names, locations and record accessors.

use std::path::PathBuf;

use super::EstateCatalog;
use super::EstateCatalogNames;
use super::EstateRecord;
use super::normalize;

impl EstateCatalog {
    /// The catalog file name inside the configuration directory.
    pub const FILE_NAME: &'static str = EstateCatalogNames::CATALOG_FILE;
    /// The name of the primary estate, the one `install` registers first.
    pub const DEFAULT_NAME: &'static str = EstateCatalogNames::DEFAULT_ESTATE;

    /// The catalog file: `<configuration>/estatecatalog.json`.
    pub fn catalog_path() -> PathBuf {
        Self::configuration_directory().join(Self::FILE_NAME)
    }

    /// The default database location a fresh install records:
    /// `<configuration>/databases`.
    pub fn initial_default_location() -> PathBuf {
        normalize(&Self::configuration_directory().join(EstateCatalogNames::DATABASES_FOLDER))
    }

    /// The registered estates. Index zero is the active estate.
    pub fn records(&self) -> &[EstateRecord] {
        &self.records
    }

    /// The active estate: index zero.
    pub fn active(&self) -> &EstateRecord {
        &self.records[0]
    }

    /// Where an estate lands when named without a path: `<default location>/<name>`.
    pub fn directory_for_bare_name(&self, name: &str) -> PathBuf {
        normalize(&self.default_location.join(name))
    }
}
