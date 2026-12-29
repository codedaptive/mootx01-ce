// EstateCatalog first-run create and the catalog file load.

use std::fs;
use std::path::Path;

use super::CatalogFile;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;
use super::EstateRecordKind;
use super::normalize;

impl EstateCatalog {
    // MARK: Create and read

    /// First run: create the catalog file recording `<configuration>/databases`
    /// as the default database location and one record, the default estate at
    /// `<default location>/default`. Refuses to overwrite: an existing file is
    /// loaded instead, so calling this twice is harmless.
    pub fn create() -> Result<Self, EstateCatalogError> {
        if Self::catalog_path().exists() {
            return Self::load();
        }
        let catalog = Self::initial();
        catalog.save()?;
        Ok(catalog)
    }

    /// The catalog a first run records, built in memory: default location
    /// `<configuration>/databases` and one registered record, `default` at
    /// `<default location>/default`. `create()` saves it; `open_frozen()`
    /// returns it unsaved.
    pub(super) fn initial() -> Self {
        let location = Self::initial_default_location();
        EstateCatalog {
            records: vec![EstateRecord::new(Self::DEFAULT_NAME, location.join(Self::DEFAULT_NAME))],
            default_location: location,
            mounted_names: Vec::new(),
        }
    }

    /// Read the catalog file. Fails when it is missing, unreadable, or empty.
    pub fn load() -> Result<Self, EstateCatalogError> {
        let path = Self::catalog_path();
        let unreadable = |detail: String| EstateCatalogError::UnreadableCatalog { path: path.clone(), detail };
        let text = fs::read_to_string(&path).map_err(|e| unreadable(e.to_string()))?;
        let file: CatalogFile = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
        if file.version != CatalogFile::CURRENT_VERSION {
            return Err(unreadable(format!("unsupported catalog version {}", file.version)));
        }
        if file.estates.is_empty() {
            return Err(EstateCatalogError::EmptyCatalog { path });
        }
        if !Path::new(&file.default_location).is_absolute() {
            return Err(unreadable("defaultLocation must be an absolute path".to_string()));
        }
        let mounted_names = file.mounted.unwrap_or_default();
        // A mounted name must be a registered estate and appear once: the
        // list is what a server starts, so a stale or repeated entry is
        // refused with the file rather than skipped.
        for (index, name) in mounted_names.iter().enumerate() {
            if !file.estates.iter().any(|entry| &entry.name == name) {
                return Err(unreadable(format!("mounted names '{name}', which is not a registered estate")));
            }
            if mounted_names[..index].contains(name) {
                return Err(unreadable(format!("mounted names '{name}' more than once")));
            }
        }
        let records = file
            .estates
            .into_iter()
            .map(|entry| {
                EstateRecord::with(entry.name, entry.path, EstateRecordKind::Registered,
                                   entry.backend.unwrap_or(EstateBackend::Sqlite))
            })
            .collect();
        Ok(EstateCatalog { default_location: normalize(Path::new(&file.default_location)), records, mounted_names })
    }
}
