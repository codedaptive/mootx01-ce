// codechi:test rit
use super::require_config_posture;
use crate::test_scratch::ScratchDir;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord, EstateRecordKind};
use persistence_kit::EstateEncryptionConfig;

type Row<'a> = (&'a str, EstateRecord, EstateEncryptionConfig, Option<&'a [u8]>, bool, Option<EstateManifestEncryption>, Result<bool, String>);

#[test]
fn require_config_posture_derives_the_posture_and_checks_it() {
    let scratch = ScratchDir::new("config-posture");
    let registered = |directory: &str| EstateRecord::new("config-posture", scratch.join(directory));
    let refused = registered("refused");
    let refused_path = refused.database_path().to_string_lossy().into_owned();
    let declared_encrypted = registered("declared-encrypted");
    let declared_encrypted_path = declared_encrypted.database_path().to_string_lossy().into_owned();
    let rows: [Row; 9] = [
        (
            "plaintext, absent file, no key",
            registered("plaintext-absent"),
            EstateEncryptionConfig::plaintext(),
            None,
            false,
            None,
            Ok(false),
        ),
        (
            "plaintext, absent file, db.key beside",
            registered("plaintext-absent-key"),
            EstateEncryptionConfig::plaintext(),
            None,
            true,
            None,
            Ok(false),
        ),
        (
            "off, non-plaintext file",
            registered("off"),
            EstateEncryptionConfig::off(),
            Some(&[0xA5u8; 32]),
            false,
            None,
            Ok(false),
        ),
        (
            "full database, absent file, no key",
            registered("full-database"),
            EstateEncryptionConfig::full_database_with_key(vec![7; 32]),
            None,
            false,
            None,
            Ok(false),
        ),
        (
            "plaintext, plaintext file, db.key beside",
            registered("pending"),
            EstateEncryptionConfig::plaintext(),
            Some(b"SQLite format 3\0"),
            true,
            None,
            Ok(true),
        ),
        (
            "plaintext, plaintext file, db.key beside, estate.json off",
            registered("declared-off"),
            EstateEncryptionConfig::plaintext(),
            Some(b"SQLite format 3\0"),
            true,
            Some(EstateManifestEncryption::Off),
            Ok(false),
        ),
        (
            "plaintext, plaintext file, no key, estate.json encrypted",
            declared_encrypted,
            EstateEncryptionConfig::plaintext(),
            Some(b"SQLite format 3\0"),
            false,
            Some(EstateManifestEncryption::Encrypted),
            Err(format!("aria-mcp: cannot open SQLite estate at {declared_encrypted_path:?}: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.")),
        ),
        (
            "plaintext, non-plaintext file",
            refused,
            EstateEncryptionConfig::plaintext(),
            Some(&[0xA5u8; 32]),
            false,
            None,
            Err(format!("aria-mcp: cannot open SQLite estate at {refused_path:?}: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.")),
        ),
        (
            "plaintext, non-plaintext file, transient record",
            EstateRecord::with(
                "config-posture",
                scratch.join("transient"),
                EstateRecordKind::Transient,
                EstateBackend::Sqlite,
            ),
            EstateEncryptionConfig::plaintext(),
            Some(&[0xA5u8; 32]),
            false,
            None,
            Ok(false),
        ),
    ];
    let mut failures = Vec::new();
    for (label, record, config, file, key_beside, declaration, expected) in rows {
        std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
        if let Some(bytes) = file {
            std::fs::write(record.database_path(), bytes).expect("the estate file is written");
        }
        if key_beside {
            std::fs::write(record.directory.join(persistence_kit::INSTALL_KEY_FILE), [0x5Au8; 32])
                .expect("the install key is written");
        }
        if let Some(encryption) = declaration {
            let schema = genius_locus_kit_migrations::composite_schema_version();
            let created = genius_locus_kit_migrations::iso8601_utc(1_790_300_000_000);
            let manifest =
                EstateManifest::new(record.name.clone(), schema, EstateFormatVersion::CURRENT, encryption, created);
            EstateCatalog::write_manifest(&manifest, &record).expect("estate.json is written");
        }
        let answer = require_config_posture(&record, &config);
        if answer != expected {
            failures.push(format!("{label}: {answer:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
