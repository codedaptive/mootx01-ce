pub(crate) fn refresh_sqlite_manifest(
    record: &genius_locus_kit::EstateRecord,
    encryption_config: &persistence_kit::EstateEncryptionConfig,
    frozen: bool,
    writes_manifest: bool,
) -> Result<(), String> {
    let pending = crate::estate_registry::require_config_posture(record, encryption_config)?;
    crate::estate_registry::require_refreshable_manifest(record, pending, frozen)?;
    if frozen || !writes_manifest || record.manifest_path().exists() {
        return Ok(());
    }
    let now_millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0);
    let outcome = genius_locus_kit_migrations::refresh_current_manifest(
        record,
        None,
        genius_locus_kit::EstateManifestEncryption::for_config(encryption_config),
        None,
        now_millis,
    )
    .map_err(|e| {
        format!("aria-mcp: estate manifest at {} could not be written: {e}", record.manifest_path().display())
    })?;
    if matches!(outcome, genius_locus_kit_migrations::ManifestRefreshOutcome::Written) {
        eprintln!(
            "aria-mcp: estate manifest refreshed (format {}, schema {})",
            genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
            genius_locus_kit_migrations::composite_schema_version()
        );
    }
    Ok(())
}
