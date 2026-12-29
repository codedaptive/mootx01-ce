use super::*;

pub(super) fn refresh_manifest_with(
    record: &EstateRecord,
    admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission,
    now_ms: i64,
    clear: impl FnOnce(&EstateRecord) -> Result<bool, StepCause>,
    resolve_backup: impl FnOnce() -> Result<persistence_kit::InstallKeyBackup, StepCause>,
) -> StepResult {
    use persistence_kit::estate_migration as migration;
    let state = migration::detect_estate_file_state(&record.database_path());
    let absent_or_empty = matches!(state, migration::EstateFileState::Absent | migration::EstateFileState::Empty);
    if absent_or_empty {
        if let Err(e) = EstateCatalog::refuse_inside_install_tree(&record.directory) {
            println!("  ✗ estate manifest not refreshed: {e}");
            return Err(StepCause::owner_display(e));
        }
    }
    match clear(record).and_then(|cleared| {
        if cleared {
            declaration_removed(record)?;
        }
        Ok(cleared)
    }) {
        Ok(true) if state == migration::EstateFileState::Plaintext => return Ok(()),
        Ok(_) => {}
        Err(e) => {
            println!(
                "  ✗ stale plaintext declaration not repaired for estate '{}' at {}: {e}",
                record.name,
                record.directory.display()
            );
            return Err(e);
        }
    }
    let declared = match manifest_refresh::declared_encryption(record) {
        Ok(declared) => declared,
        Err(e) => {
            println!("  ✗ estate manifest not refreshed: {e}");
            return Err(StepCause::owner_display(e));
        }
    };
    let file_backed = matches!(record.backend, genius_locus_kit::EstateBackend::Sqlite);
    let posture = if !file_backed
        && state == migration::EstateFileState::Absent
        && declared != Some(EstateManifestEncryption::Off)
    {
        EstateManifestEncryption::Plaintext
    } else {
        manifest_posture(state, declared)
    };
    if file_backed
        && posture == EstateManifestEncryption::Encrypted
        && record.kind == EstateRecordKind::Registered
        && absent_or_empty
    {
        let provided = resolve_backup().map_err(|cause| cause.to_string()).and_then(|backup| {
            crate::commands::db::provide_install_key(&record.database_path(), declared, &backup)
                .map_err(|e| e.to_string())
        });
        if let Err(e) = provided {
            println!(
                "  ✗ estate manifest not refreshed: no install key for {}: {e}",
                record.directory.display()
            );
            return Ok(());
        }
    }
    let format = genius_locus_kit::estate_format::EstateFormatVersion::CURRENT;
    schema_step_recorder::record(schema_step_recorder::SchemaStepOperation::ManifestRefresh);
    use manifest_refresh::ManifestRefreshOutcome::{AlreadyMatched, Pending, Written};
    match manifest_refresh::refresh_current_manifest(record, Some(admission), posture, kept_declaration(state, declared), now_ms) {
        Ok(Written) => println!(
            "  ✓ estate manifest refreshed (format {}.{}, schema {})",
            format.major,
            format.minor,
            manifest_refresh::composite_schema_version()
        ),
        Ok(AlreadyMatched | Pending) => {}
        Err(manifest_refresh::ManifestRefreshError::PostureMismatch(m)) => return Err(refuse_posture(&m)),
        Err(e) => {
            println!("  ✗ estate manifest not refreshed: {e}");
            return Err(StepCause::owner_display(e));
        }
    }
    Ok(())
}
