use super::*;

pub fn provision_database(
    record: &EstateRecord,
    now_millis: i64,
    backup: Option<&InstallKeyBackup>,
) -> Result<(), String> {
    if record.database_path().exists() {
        return Ok(());
    }
    if let EstateBackend::Postgresql { .. } = record.backend {
        return Err(EstateOpenPostureError::BackendHasNoDatabaseFile {
            name: record.name.clone(),
            backend: record.backend.kind_name().to_string(),
        }
        .to_string());
    }
    let manifest = EstateOpenPosture::manifest_encryption_of(record).map_err(|e| e.to_string())?;
    let (_posture, encryption_config, _key_origin, _declaration) = EstateOpenPosture::resolve_file_with_key_origin(
        &record.database_path(),
        record.kind == EstateRecordKind::Registered,
        manifest,
        backup,
    )
    .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&record.directory).map_err(|e| e.to_string())?;
    // Read once the directory exists: the token binds the database path with its
    // parent resolved. A path that is not absent or a zero-length regular file
    // is not a new database.
    let new_database = sqlite_file(&record.database_path())
        .map_err(|e| format!("could not provision estate '{}': {e:?}", record.name))?
        .ok_or_else(|| format!(
            "could not provision estate '{}': {} is not a new database",
            record.name,
            record.database_path().display()
        ))?;
    if !record.manifest_path().exists() {
        let manifest = EstateManifest::new(
            &record.name,
            composite_schema_version(),
            EstateFormatVersion::CURRENT,
            EstateManifestEncryption::for_config(&encryption_config),
            iso8601_utc(now_millis),
        );
        EstateCatalog::write_manifest(&manifest, record).map_err(|e| e.to_string())?;
    }
    // The store creates the schema and adopts the install key for encrypted
    // registered estates. The open takes the backup the caller names, not the
    // platform default that `from_path` would use, so a scratch backup stays
    // in its scratch directory. A plaintext estate names none; its open reaches
    // the platform default only when a `db.key` already sits beside the missing
    // database. The estate ID is a stand-in, as in `from_path`:
    // the manifest holds the canonical estate UUID.
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: record.database_path().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    if let Some(backup) = backup {
        config = config.with_install_key_backup(backup.clone());
    }
    let store = SqliteDrawerStore::from_path_with_config(config, now_millis, None)
        .map_err(|e| format!("could not provision estate '{}': {e:?}", record.name))?;
    // A format stamp promises the complete current layout, not just LocusKit:
    // `create_current_layout` creates every current schema, then stamps
    // `CURRENT`. It spends the token taken above, and refuses a database that is
    // already stamped or is not the one the token names. Existing estates
    // returned above remain upgrade-only.
    let mut coordinator = genius_locus_kit::EstateCoordinator::new();
    let handle = coordinator.open(
        std::sync::Arc::new(store),
        locus_kit::estate_types::OwnerCredentials::new("aria-mcp-default"), 0, 100,
    ).map_err(|e| format!("could not open fresh estate '{}': {e:?}", record.name))?;
    if let Err(e) = coordinator.provision_default_encoder_if_absent(&handle) {
        let _ = coordinator.close(&handle);
        return Err(format!("could not provision the default encoder for '{}': {e:?}", record.name));
    }
    let admission = coordinator.create_current_layout(&handle, new_database, now_millis);
    let close = coordinator.close(&handle);
    admission.map_err(|e| format!("could not provision current layout for '{}': {e:?}", record.name))?;
    close.map_err(|e| format!("could not close fresh estate '{}': {e:?}", record.name))?;
    Ok(())
}
