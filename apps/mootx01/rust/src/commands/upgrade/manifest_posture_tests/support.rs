use super::*;

pub(super) fn never_removed(record: &EstateRecord) -> Result<bool, StepCause> {
    let _guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let scratch = crate::test_support::ScratchDir::new("no-clear");
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    EstateCatalog::open().unwrap();
    let cleared = clear_plaintext_declaration_before_key(record)?;
    assert!(!cleared, "{} must keep its declaration", record.name);
    Ok(cleared)
}

/// A registered SQLite estate with its directory made and no manifest.
pub(super) fn registered_sqlite(scratch: &crate::test_support::ScratchDir, name: &str) -> EstateRecord {
    let record = EstateRecord::with(name, scratch.join(name),
        EstateRecordKind::Registered, EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    record
}

pub(super) fn declare(record: &EstateRecord, format: EstateFormatVersion, encryption: EstateManifestEncryption) {
    let manifest = EstateManifest::new(record.name.clone(), manifest_refresh::composite_schema_version(), format,
        encryption, "2023-11-14T22:13:20Z");
    EstateCatalog::write_manifest(&manifest, record).expect("setup: the manifest is written");
}

/// The rendered reason a failed declaration repair carries: the text the
/// shared failure line prints after `<directory>: `.
pub(super) fn repair_reason(result: StepResult) -> String {
    result.expect_err("the declaration repair fails the step").to_string()
}
