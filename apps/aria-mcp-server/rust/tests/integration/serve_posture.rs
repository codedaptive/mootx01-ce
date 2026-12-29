// codechi:test zit

use crate::support::{run_aria_mcp, tree, Mootx01Env, Scratch};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord, EstateRecordKind};

fn serve_with_posture(
    declaration: Option<EstateManifestEncryption>,
    expected_manifest: EstateManifestEncryption,
    encrypted: bool,
) {
    let scratch = Scratch::new();
    EstateCatalog::set_configuration_directory_override(Some(scratch.configuration()));
    let catalog = EstateCatalog::create();
    EstateCatalog::set_configuration_directory_override(None);
    let record = catalog.expect("create catalog").active().clone();
    assert_eq!(record.kind, EstateRecordKind::Registered);
    assert!(matches!(record.backend, EstateBackend::Sqlite));
    if let Some(encryption) = declaration {
        let manifest = EstateManifest::new(
            &record.name, 1, EstateFormatVersion::CURRENT, encryption, "2026-01-01T00:00:00Z",
        );
        EstateCatalog::write_manifest(&manifest, &record).expect("write declaration");
    }
    assert!(!record.database_path().exists(), "premise: no database");

    let output = run_aria_mcp(
        &scratch, &[], Mootx01Env::Cleared,
        &[("MOOTX01_HTTP_PORT", None), ("MOOTX01_FROZEN", None)],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(stderr.contains(&format!("aria-mcp: estate '{}' [Registered]", record.name)), "stderr: {stderr}");
    assert!(stderr.contains("stdin closed, exiting"), "stderr: {stderr}");
    let database = std::fs::read(record.database_path()).expect("read database");
    assert!(!database.is_empty(), "database is empty");
    assert_eq!(database.starts_with(b"SQLite format 3\0"), !encrypted, "unexpected database header");
    let keys: Vec<_> = tree(&scratch.0).into_iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "db.key"))
        .collect();
    if encrypted {
        assert_eq!(keys, [record.directory.join("db.key").strip_prefix(&scratch.0).unwrap().to_path_buf()]);
    } else {
        assert!(keys.is_empty(), "unexpected keys: {keys:?}");
        assert!(!scratch.0.join(".mootx01-key-backup").exists());
    }
    assert_eq!(EstateCatalog::read_manifest(&record).expect("read manifest").encryption, expected_manifest);
}

#[test]
fn registered_plaintext_manifest_serves_plaintext() {
    serve_with_posture(Some(EstateManifestEncryption::Plaintext), EstateManifestEncryption::Plaintext, false);
}

#[test]
fn registered_without_manifest_serves_encrypted() {
    serve_with_posture(None, EstateManifestEncryption::Encrypted, true);
}

#[test]
fn registered_off_manifest_serves_without_encryption() {
    serve_with_posture(Some(EstateManifestEncryption::Off), EstateManifestEncryption::Off, false);
}

#[test]
fn transient_sqlite_posture_serves_no_manifest() {
    transient_sqlite_posture_serves("no manifest", None);
}

#[test]
fn transient_sqlite_posture_serves_off_manifest() {
    transient_sqlite_posture_serves("off manifest", Some(EstateManifestEncryption::Off));
}

fn transient_sqlite_posture_serves(label: &str, declaration: Option<EstateManifestEncryption>) {
    let scratch = Scratch::new();
    EstateCatalog::set_configuration_directory_override(Some(scratch.configuration()));
    let catalog = EstateCatalog::create();
    EstateCatalog::set_configuration_directory_override(None);
    catalog.unwrap_or_else(|error| panic!("{label}: create catalog: {error}"));
    let directory = scratch.0.join("est/x");
    let record = EstateRecord::with("x", &directory, EstateRecordKind::Transient, EstateBackend::Sqlite);
    if let Some(encryption) = declaration {
        let manifest = EstateManifest::new("x", 1, EstateFormatVersion::CURRENT, encryption, "2026-01-01T00:00:00Z");
        EstateCatalog::write_manifest(&manifest, &record)
            .unwrap_or_else(|error| panic!("{label}: write manifest: {error}"));
    }
    let output = run_aria_mcp(
        &scratch, &["--db", directory.to_str().expect("UTF-8 scratch path")], Mootx01Env::Cleared,
        &[("MOOTX01_HTTP_PORT", None), ("MOOTX01_FROZEN", None)],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{label}: stderr: {stderr}");
    assert!(stderr.contains("aria-mcp: estate 'x' [Transient]"), "{label}: stderr: {stderr}");
    assert!(stderr.contains("stdin closed, exiting"), "{label}: stderr: {stderr}");
    let database = std::fs::read(record.database_path())
        .unwrap_or_else(|error| panic!("{label}: read database: {error}"));
    assert!(!database.is_empty(), "{label}: empty database");
    assert!(database.starts_with(b"SQLite format 3\0"), "{label}: unexpected database header");
    let keys: Vec<_> = tree(&scratch.0).into_iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "db.key"))
        .collect();
    assert!(keys.is_empty(), "{label}: unexpected keys: {keys:?}");
    assert!(!scratch.0.join(".mootx01-key-backup").exists(), "{label}: unexpected key backup");
    let manifest = EstateCatalog::read_manifest(&record)
        .unwrap_or_else(|error| panic!("{label}: read manifest: {error}"));
    assert_eq!(manifest.encryption, EstateManifestEncryption::Off, "{label}: manifest encryption");
}
