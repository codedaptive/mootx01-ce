// codechi:test rit
use super::*;

#[test]
fn off_declaration_stays_off() {
    let scratch = crate::test_support::ScratchDir::new("off-declaration");
    let mut failures = Vec::new();
    for (name, contents, non_sqlite) in [
        ("absent", None, false),
        ("empty", Some(b"" as &[u8]), false),
        ("plaintext", Some(b"SQLite format 3\0" as &[u8]), false),
        ("ciphertext", Some(b"ciphertext fixture" as &[u8]), false),
        ("non-sqlite", None, true),
    ] {
        let mut record = registered_sqlite(&scratch, name);
        if non_sqlite {
            record.backend = EstateBackend::Postgresql { connection_string: "fixture".into() };
        }
        declare(&record, EstateFormatVersion::CURRENT, EstateManifestEncryption::Off);
        let before = std::fs::read(record.manifest_path()).unwrap();
        if let Some(contents) = contents {
            std::fs::write(record.database_path(), contents).unwrap();
        }
        let calls = std::cell::Cell::new(0);
        let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || {
            calls.set(calls.get() + 1);
            Ok(persistence_kit::InstallKeyBackup::Directory(scratch.join(format!("backup-{name}"))))
        });
        let mut row = Vec::new();
        if result.is_err() { row.push(format!("expected Ok(()), got {result:?}")); }
        if calls.get() != 0 { row.push("backup was resolved".into()); }
        if std::fs::read(record.manifest_path()).unwrap() != before { row.push("manifest changed".into()); }
        if EstateCatalog::read_manifest(&record).unwrap().encryption != EstateManifestEncryption::Off {
            row.push("manifest no longer declares Off".into());
        }
        if record.directory.join("db.key").exists() { row.push("db.key was created".into()); }
        if row.is_empty() {
            eprintln!("{name}: passed");
        } else {
            failures.push(format!("{name}: {}", row.join(", ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
