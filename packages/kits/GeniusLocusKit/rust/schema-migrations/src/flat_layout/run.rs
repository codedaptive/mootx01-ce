use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use genius_locus_kit::estate_catalog::EstateRecord;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::install_key_conflict::install_key_conflict;
use super::relocate_install_key::relocate_install_key;
use super::{FlatLayoutMigration, FlatLayoutMigrationError, FlatLayoutOutcome};
use crate::require_schema_upgrade_admission;

impl FlatLayoutMigration {
    /// Moves the flat estate in `configuration_directory` into the directory of
    /// `into`, the registered default record.
    ///
    /// Refuses without `admission` before any effect, and refuses with nothing
    /// touched when the record already has a database. A key held for the
    /// record that cannot be read, or that differs from the flat key, refuses
    /// with `RefusedKeyConflict` before anything is created; when the keys are
    /// equal, both copies stay; with no flat key, a readable key there does not
    /// stop the move. The install key moves first, then the files of
    /// `MOVE_ORDER`; absent files are skipped. A file already at a destination
    /// is never replaced: the move stops there with `Io`. A move that stopped
    /// part way is finished by the next run. The refusals and the completed
    /// move are reported on stderr.
    pub fn run(
        configuration_directory: &Path,
        into: &EstateRecord,
        admission: Option<&SchemaUpgradeAdmission>,
    ) -> Result<FlatLayoutOutcome, FlatLayoutMigrationError> {
        require_schema_upgrade_admission(admission)?;
        if !Self::pending_for_record(configuration_directory, into) {
            return Ok(FlatLayoutOutcome::NothingToMove);
        }
        let catalog = into.database_path();
        if catalog.exists() {
            let flat = Self::flat_database_path(configuration_directory);
            eprintln!(
                "flat estate at {} and catalog estate at {} both exist; refusing",
                flat.display(),
                catalog.display()
            );
            return Ok(FlatLayoutOutcome::Refused { flat, catalog });
        }
        if install_key_conflict(configuration_directory, into)? {
            eprintln!("the key held for {} cannot be shown to be this estate's; refusing", catalog.display());
            return Ok(FlatLayoutOutcome::RefusedKeyConflict { destination: catalog });
        }
        fs::create_dir_all(&into.directory)
            .map_err(|error| FlatLayoutMigrationError::io(&into.directory, error))?;
        relocate_install_key(configuration_directory, &into.directory)?;
        let mut files = Vec::new();
        for name in Self::MOVE_ORDER {
            if move_file(&configuration_directory.join(name), &into.directory.join(name))? {
                files.push(name.to_string());
            }
        }
        eprintln!("flat estate moved into {}: {}", into.directory.display(), files.join(", "));
        Ok(FlatLayoutOutcome::Moved { files })
    }
}

fn move_file(source: &Path, destination: &Path) -> Result<bool, FlatLayoutMigrationError> {
    if !source.exists() {
        return Ok(false);
    }
    if destination.symlink_metadata().is_ok() {
        return Err(FlatLayoutMigrationError::io(destination, ErrorKind::AlreadyExists.into()));
    }
    match fs::rename(source, destination) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(FlatLayoutMigrationError::io(source, error)),
    }
}
