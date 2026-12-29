// EstateCatalog::unlink_verified_manifest: delete a record's manifest after checking its files.

use std::fs;
use std::io;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;

impl EstateCatalog {
    /// Delete the manifest of `record` once `verify_files_stay_inside` accepts
    /// the estate and the manifest is a regular file. An absent one is success.
    pub(super) fn unlink_verified_manifest(record: &EstateRecord) -> Result<(), EstateCatalogError> {
        Self::verify_files_stay_inside(record)?;
        let manifest = record.manifest_path();
        let metadata = match fs::symlink_metadata(&manifest) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(Self::cannot_tell_whether_present(record, &manifest, error)),
        };
        if !metadata.file_type().is_file() {
            return Err(EstateCatalogError::UnreadableEstateManifest {
                path: manifest,
                detail: "not a regular file; left in place".to_string(),
            });
        }
        // The file is removed without being read: its content is not consulted.
        fs::remove_file(&manifest)
            .map_err(|e| EstateCatalogError::UnwritableCatalog { path: manifest.clone(), detail: e.to_string() })
    }
}
