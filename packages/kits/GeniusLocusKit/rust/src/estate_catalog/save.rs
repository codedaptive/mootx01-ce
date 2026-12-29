// EstateCatalog name rule and the atomic catalog file save.

use std::fs;
use std::io;

use super::CatalogEntry;
use super::CatalogFile;
use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecordKind;
use super::write_atomically::write_atomically;

impl EstateCatalog {
    /// An estate name is one path component: non-empty, not `.` or `..`,
    /// and free of path separators.
    pub fn is_valid_name(name: &str) -> bool {
        !name.is_empty() && name != "." && name != ".." && !name.contains('/') && !name.contains('\\')
    }

    /// Write the catalog file atomically from the current records.
    pub(super) fn save(&self) -> Result<(), EstateCatalogError> {
        let path = Self::catalog_path();
        // Transient records never reach the file.
        let file = CatalogFile {
            default_location: self.default_location.to_string_lossy().into_owned(),
            estates: self
                .records
                .iter()
                .filter(|r| r.kind == EstateRecordKind::Registered)
                .map(|r| CatalogEntry {
                    backend: match &r.backend {
                        EstateBackend::Sqlite => None,
                        other => Some(other.clone()),
                    },
                    name: r.name.clone(),
                    path: r.directory.to_string_lossy().into_owned(),
                })
                .collect(),
            // Omitted when empty, so a catalog with no mounts is byte-identical
            // to one written before the field existed.
            mounted: if self.mounted_names.is_empty() { None } else { Some(self.mounted_names.clone()) },
            version: CatalogFile::CURRENT_VERSION,
        };
        let write = || -> io::Result<()> {
            let text = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
            fs::create_dir_all(Self::configuration_directory())?;
            write_atomically(&path, text.as_bytes())
        };
        write().map_err(|e| EstateCatalogError::UnwritableCatalog { path: Self::catalog_path(), detail: e.to_string() })
    }
}
