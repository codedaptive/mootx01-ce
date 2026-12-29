use std::fs;
use std::path::Path;

use genius_locus_kit::estate_catalog::EstateRecord;
use persistence_kit::{install_key_path, remove_install_key, InstallKeyBackup};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{
    CandidateProof, FlatLayoutMigration, FlatLayoutMigrationError, FlatLayoutOutcome, FlatLayoutReclaimOutcome,
};
use crate::require_schema_upgrade_admission;

impl FlatLayoutMigration {
    /// Moves the flat estate into the default record's directory, first
    /// retiring a catalog estate there that holds only seeded charters.
    ///
    /// Refuses without `admission` before any effect. With no flat estate
    /// pending, or no catalog database, this is `run`. Otherwise
    /// `prove_seeded_only` decides: a refusal removes and moves nothing; a
    /// proof removes the catalog estate's files, then its install key and
    /// backup record, and runs the move. A key that cannot be removed is `Io`
    /// naming it: the catalog estate's files stay removed and the flat estate
    /// stays where it is. A `RefusedKeyConflict` from `run` passes through
    /// unchanged in `Moved`. Refusals, the retired files and a key that cannot be
    /// removed are reported on stderr. `now_ms` is epoch milliseconds;
    /// `key_backup: None` is `InstallKeyBackup::platform_default()`.
    pub fn reclaim_default_slot(
        configuration_directory: &Path,
        record: &EstateRecord,
        admission: Option<&SchemaUpgradeAdmission>,
        owner_identifier: &str,
        now_ms: i64,
        key_backup: Option<&InstallKeyBackup>,
    ) -> Result<FlatLayoutReclaimOutcome, FlatLayoutMigrationError> {
        require_schema_upgrade_admission(admission)?;
        let catalog = record.database_path();
        if !Self::pending_for_record(configuration_directory, record) || !catalog.exists() {
            return Self::run(configuration_directory, record, admission).map(FlatLayoutReclaimOutcome::Moved);
        }
        if let CandidateProof::Refused(reason) =
            Self::prove_seeded_only(record, owner_identifier, now_ms)
        {
            eprintln!("catalog estate at {} not retired: {reason}", catalog.display());
            return Ok(FlatLayoutReclaimOutcome::Refused {
                flat: Self::flat_database_path(configuration_directory),
                catalog,
                reason,
            });
        }
        let retired = retire_files(record)?;
        dispose_install_key(&record.directory, key_backup)?;
        eprintln!(
            "catalog estate at {} held only seeded charters; retired {}",
            record.directory.display(),
            retired.join(", ")
        );
        Ok(match Self::run(configuration_directory, record, admission)? {
            FlatLayoutOutcome::Moved { files } => FlatLayoutReclaimOutcome::Reclaimed { retired, moved: files },
            outcome @ FlatLayoutOutcome::RefusedKeyConflict { .. } => FlatLayoutReclaimOutcome::Moved(outcome),
            FlatLayoutOutcome::NothingToMove | FlatLayoutOutcome::Refused { .. } => {
                FlatLayoutReclaimOutcome::Moved(FlatLayoutOutcome::NothingToMove)
            }
        })
    }
}

fn retire_files(record: &EstateRecord) -> Result<Vec<String>, FlatLayoutMigrationError> {
    let mut retired = Vec::new();
    for path in record.owned_file_paths().into_iter().chain([record.legacy_encryption_opt_out_path()]) {
        if !path.exists() {
            continue;
        }
        fs::remove_file(&path).map_err(|error| FlatLayoutMigrationError::io(&path, error))?;
        retired.extend(path.file_name().map(|name| name.to_string_lossy().into_owned()));
    }
    Ok(retired)
}

fn dispose_install_key(
    directory: &Path,
    key_backup: Option<&InstallKeyBackup>,
) -> Result<(), FlatLayoutMigrationError> {
    key_backup
        .cloned()
        .map_or_else(InstallKeyBackup::platform_default, Ok)
        .and_then(|backup| remove_install_key(directory, &backup))
        .map_err(|error| {
            eprintln!("catalog estate retired but its key could not be removed: {error}");
            FlatLayoutMigrationError::Io { path: install_key_path(directory), detail: error.to_string() }
        })
}
