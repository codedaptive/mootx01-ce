// codechi:test rit
// Unit tests of the manifest refresh, the plaintext check and the date text.

use super::*;
use genius_locus_kit::estate_catalog::{
    EstateBackend, EstateCatalog, EstateCatalogError, EstateManifestEncryption, EstateRecord, EstateRecordKind,
};
use genius_locus_kit::estate_format::EstateFormatVersion;

/// A transient record inside a scratch directory; the directory goes when
/// the returned guard drops, pass or panic.
fn scratch_record(tag: &str) -> (crate::test_scratch::ScratchDir, EstateRecord) {
    let dir = crate::test_scratch::ScratchDir::new(&format!("estate-manifest-refresh-{tag}"));
    let record = EstateRecord::with("scratch", dir.join("scratch"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    (dir, record)
}

/// A first refresh writes
/// `created` from `now`; a later refresh with a different clock and
/// posture preserves `created` and rewrites the rest; an equal manifest
/// returns false and leaves the bytes alone.
#[test]
fn refresh_writes_once_preserves_created_and_reports_no_change() {
    let (_dir, record) = scratch_record("created");
    assert!(refresh(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted, 1_788_825_600_000).unwrap());
    let first = EstateCatalog::read_manifest(&record).unwrap();
    assert_eq!(first.created, "2026-09-08T00:00:00Z");
    assert_eq!(first.encryption, EstateManifestEncryption::Encrypted);
    assert_eq!(first.schema_version, composite_schema_version());
    assert!(matches!(declares_plaintext(&record), Ok(false)));
    // Same facts, later clock: nothing written, bytes untouched.
    let bytes = std::fs::read(record.manifest_path()).unwrap();
    assert!(!refresh(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted, 1_788_912_000_000).unwrap());
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), bytes);
    // A changed posture: rewritten, `created` preserved from the first write.
    assert!(refresh(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Plaintext, 1_788_912_000_000).unwrap());
    let second = EstateCatalog::read_manifest(&record).unwrap();
    assert_eq!(second.created, "2026-09-08T00:00:00Z", "`created` is the first write's instant");
    assert_eq!(second.encryption, EstateManifestEncryption::Plaintext);
    assert_eq!(second.format_version, EstateFormatVersion::CURRENT);
    assert!(matches!(declares_plaintext(&record), Ok(true)));
    assert!(refresh(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Off, 1_788_912_000_000).unwrap());
    let text = std::fs::read_to_string(record.manifest_path()).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["encryption"], "off");
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Off);
}

/// A manifest the catalog refuses is returned as the catalog's error and
/// is never overwritten: the file's bytes and its `created` survive.
#[test]
fn refresh_refuses_to_overwrite_a_manifest_it_could_not_read() {
    let (_dir, record) = scratch_record("refused");
    std::fs::create_dir_all(&record.directory).unwrap();
    let rogue = r#"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2020-01-01T00:00:00Z","path":"/elsewhere"}"#;
    std::fs::write(record.manifest_path(), rogue).unwrap();
    let refused = refresh(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted, 1_788_825_600_000);
    match refused {
        Err(EstateCatalogError::UnreadableEstateManifest { detail, .. }) => assert!(detail.contains("path"), "{detail}"),
        other => panic!("expected the catalog's refusal, got {other:?}"),
    }
    assert_eq!(std::fs::read_to_string(record.manifest_path()).unwrap(), rogue, "the refused file is untouched");
    // A foreign name is refused by both refresh and the declaration reader.
    std::fs::write(record.manifest_path(),
        r#"{"fileVersion":1,"name":"other","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2020-01-01T00:00:00Z"}"#).unwrap();
    assert!(matches!(refresh(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Encrypted, 0),
                     Err(EstateCatalogError::UnreadableEstateManifest { .. })));
    assert!(matches!(declares_plaintext(&record), Err(EstateCatalogError::UnreadableEstateManifest { .. })));
}

#[test]
fn declared_encryption_reads_the_manifest_or_returns_the_refusal() {
    let mut failures = Vec::new();
    for (row, written, expected) in [
        ("absent", None, None),
        ("encrypted", Some(("scratch", EstateManifestEncryption::Encrypted)), Some(EstateManifestEncryption::Encrypted)),
        ("plaintext", Some(("scratch", EstateManifestEncryption::Plaintext)), Some(EstateManifestEncryption::Plaintext)),
        ("off", Some(("scratch", EstateManifestEncryption::Off)), Some(EstateManifestEncryption::Off)),
        ("foreign-name", Some(("other", EstateManifestEncryption::Plaintext)), None),
    ] {
        let result = std::panic::catch_unwind(|| {
            let (_dir, record) = scratch_record(&format!("declared-{row}"));
            if let Some((name, encryption)) = written {
                let named = EstateRecord::with(name, &record.directory, EstateRecordKind::Transient, EstateBackend::Sqlite);
                assert!(refresh(&named, EstateFormatVersion::CURRENT, encryption, 0).unwrap());
            }
            let actual = declared_encryption(&record);
            if row == "foreign-name" {
                assert!(matches!(actual, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{actual:?}");
            } else {
                assert_eq!(actual.unwrap(), expected);
            }
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn declares_plaintext_reads_the_manifest_or_returns_the_refusal() {
    let mut failures = Vec::new();
    for (row, written, expected) in [
        ("absent", None, false),
        ("encrypted", Some(("scratch", EstateManifestEncryption::Encrypted)), false),
        ("plaintext", Some(("scratch", EstateManifestEncryption::Plaintext)), true),
        ("off", Some(("scratch", EstateManifestEncryption::Off)), false),
        ("foreign-name", Some(("other", EstateManifestEncryption::Plaintext)), false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let (_dir, record) = scratch_record(&format!("plaintext-{row}"));
            if let Some((name, encryption)) = written {
                let named = EstateRecord::with(name, &record.directory, EstateRecordKind::Transient, EstateBackend::Sqlite);
                assert!(refresh(&named, EstateFormatVersion::CURRENT, encryption, 0).unwrap());
            }
            let actual = declares_plaintext(&record);
            if row == "foreign-name" {
                assert!(matches!(actual, Err(EstateCatalogError::UnreadableEstateManifest { .. })), "{actual:?}");
            } else {
                assert_eq!(actual.unwrap(), expected);
            }
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn iso8601_matches_known_instants() {
    assert_eq!(iso8601_utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(iso8601_utc(1_788_825_600_000), "2026-09-08T00:00:00Z");
    assert_eq!(iso8601_utc(951_782_400_000), "2000-02-29T00:00:00Z");
    assert_eq!(iso8601_utc(1_735_603_200_000 + 86_399_000), "2024-12-31T23:59:59Z");
}
