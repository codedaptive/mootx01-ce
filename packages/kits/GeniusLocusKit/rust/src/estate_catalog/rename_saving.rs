// EstateCatalog rename: the estate's manifest name, then the catalog file,
// with the catalog save passed in.

use std::fs;
use std::io;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateManifest;
use super::EstateRecord;
use super::EstateRecordKind;

impl EstateCatalog {
    pub(super) fn rename_saving(
        &mut self,
        name: &str,
        new_name: &str,
        save: impl FnOnce(&EstateCatalog) -> Result<(), EstateCatalogError>,
    ) -> Result<(), EstateCatalogError> {
        if !Self::is_valid_name(new_name) {
            return Err(EstateCatalogError::InvalidName(new_name.to_string()));
        }
        let index = self
            .registered_position(name)
            .ok_or_else(|| EstateCatalogError::UnknownName(name.to_string()))?;
        if new_name != name && self.registered_position(new_name).is_some() {
            return Err(EstateCatalogError::DuplicateName(new_name.to_string()));
        }
        let mut renamed = self.clone();
        let old_record = &self.records[index];
        renamed.records[index] = EstateRecord::with(
            new_name, old_record.directory.clone(), EstateRecordKind::Registered, old_record.backend.clone());
        for mounted in renamed.mounted_names.iter_mut().filter(|m| m.as_str() == name) {
            *mounted = new_name.to_string();
        }
        let old_manifest = manifest_to_rename(old_record)?;
        if let Some(old) = &old_manifest {
            let manifest = EstateManifest { name: new_name.to_string(), ..old.clone() };
            Self::write_manifest(&manifest, &renamed.records[index])?;
        }
        if let Err(error) = save(&renamed) {
            if let Some(old) = &old_manifest {
                let _ = Self::write_manifest(old, old_record);
            }
            return Err(error);
        }
        *self = renamed;
        Ok(())
    }
}

fn manifest_to_rename(record: &EstateRecord) -> Result<Option<EstateManifest>, EstateCatalogError> {
    match fs::symlink_metadata(record.manifest_path()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        _ => EstateCatalog::read_manifest(record).map(Some),
    }
}
