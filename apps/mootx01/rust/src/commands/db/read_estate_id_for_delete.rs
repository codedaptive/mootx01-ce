use super::*;

/// Read the database manifest's UUID through a non-federating GeniusLocusKit
/// open, without contacting the identity key store. Absent and empty files are
/// refused before opening, so this read cannot provision a new database or mint
/// its db key. Close the handle before returning the UUID for key disposal.
pub(crate) fn read_estate_id_for_delete(
    record: &EstateRecord,
    backup: &InstallKeyBackup,
    now_millis: i64,
) -> Result<Uuid, String> {
    let path = record.database_path();
    if matches!(detect_estate_file_state(&path), EstateFileState::Absent | EstateFileState::Empty) {
        return Err(format!("estate database '{}' is absent or empty", path.display()));
    }
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup.clone());
    let store = SqliteDrawerStore::from_path_with_config(config, now_millis, None)
        .map_err(|e| format!("could not open estate database: {e:?}"))?;
    let mut coordinator = genius_locus_kit::EstateCoordinator::new();
    let handle = coordinator.open(
        std::sync::Arc::new(store),
        locus_kit::estate_types::OwnerCredentials::new("aria-mcp-default"), 0, 100,
    ).map_err(|e| format!("could not read estate identity: {e:?}"))?;
    let estate_id = Uuid::from_bytes(handle.estate_uuid);
    coordinator.close(&handle)
        .map_err(|e| format!("could not close estate identity read: {e:?}"))?;
    #[cfg(test)]
    create_cleanup_hooks::after_identity_read(estate_id);
    Ok(estate_id)
}
