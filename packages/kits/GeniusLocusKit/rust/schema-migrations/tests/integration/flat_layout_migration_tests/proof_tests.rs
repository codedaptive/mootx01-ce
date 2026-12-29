use super::*;
use genius_locus_kit::estate_catalog::{EstateManifest, EstateManifestEncryption};
use genius_locus_kit::estate_format::EstateFormatVersion;

rows!(proof_seeded_or_user_content_without_writes;
    proof_accepts_seeded_only_without_writes: false,
    proof_refuses_user_content_without_writes: true,
);

fn proof_seeded_or_user_content_without_writes(user_content: bool) {
    let dir = ScratchDir::new("flat-proof-seeded");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    seed_catalog_estate(&dir, &record, user_content);
    let before = snapshot(&dir, &record);
    let proof = FlatLayoutMigration::prove_seeded_only(&record, OWNER, NOW);
    if user_content {
        assert_eq!(proof, CandidateProof::Refused(ReclaimRefusal::UserContent(
            "a room 'Agentic Memory/notes' outside the seeded charter rooms".into())));
    } else {
        assert_eq!(proof, CandidateProof::SeededOnly);
    }
    assert_unchanged(&before, &dir, &record);
}

#[test]
fn proof_refuses_off_recorded_ciphertext_naming_path() {
    let dir = ScratchDir::new("flat-proof-off-ciphertext");
    let record = record(&dir);
    EstateCatalog::write_manifest(&EstateManifest::new("default", 1, EstateFormatVersion::CURRENT,
        EstateManifestEncryption::Off, "2026-09-08T00:00:00Z"), &record).unwrap();
    fs::write(record.database_path(), [0xA7; 4096]).unwrap();
    let before = snapshot(&dir, &record);
    let proof = FlatLayoutMigration::prove_seeded_only(&record, OWNER, NOW);
    match proof {
        CandidateProof::Refused(ReclaimRefusal::Unreadable(text)) => {
            assert!(text.contains(record.database_path().to_str().unwrap()));
            assert!(text.contains("is not a plaintext SQLite file"));
        }
        other => panic!("expected an unreadable refusal, got {other:?}"),
    }
    assert_unchanged(&before, &dir, &record);
}

rows!(proof_reads_the_candidate_key_without_writing_key_files;
    proof_does_not_restore_a_missing_key: false,
    proof_does_not_write_a_missing_backup_record: true,
);

fn proof_reads_the_candidate_key_without_writing_key_files(key_present: bool) {
    let dir = ScratchDir::new("flat-proof-key");
    let record = record(&dir);
    fs::create_dir_all(&record.directory).unwrap();
    encrypted_flat_estate(&record.directory);
    let key = record.directory.join("db.key");
    if !key_present {
        persistence_kit::load_install_key(&record.directory, &backup(&dir)).unwrap();
        fs::remove_file(&key).unwrap();
    }
    let before = snapshot(&dir, &record);
    match FlatLayoutMigration::prove_seeded_only(&record, OWNER, NOW) {
        CandidateProof::Refused(ReclaimRefusal::Unreadable(text)) => {
            assert_eq!(text.contains(key.to_str().unwrap()), !key_present, "{text}");
        }
        other => panic!("expected an unreadable refusal, got {other:?}"),
    }
    assert_unchanged(&before, &dir, &record);
    assert_eq!(key.exists(), key_present);
    assert_eq!(dir.join("backup").exists(), !key_present);
}

rows!(proof_refuses_absent_and_empty_without_creating_files;
    proof_refuses_absent: false,
    proof_refuses_empty: true,
);

fn proof_refuses_absent_and_empty_without_creating_files(empty: bool) {
    {
        let dir = ScratchDir::new("flat-proof-missing");
        let record = record(&dir);
        if empty {
            fs::create_dir_all(&record.directory).unwrap();
            fs::write(record.database_path(), b"").unwrap();
        }
        assert_eq!(FlatLayoutMigration::prove_seeded_only(&record, "flat-layout-tests", 1_700_000_000_000),
            CandidateProof::Refused(ReclaimRefusal::Unreadable(format!(
                "the catalog estate at {} is absent or empty", record.database_path().display()))));
        if empty {
            assert_eq!(fs::read(record.database_path()).unwrap(), b"");
            assert_eq!(fs::read_dir(&record.directory).unwrap().count(), 1);
        } else {
            assert!(!record.directory.exists());
        }
    }
}

#[test]
fn proof_refuses_rollback_journal_before_opening() {
    let dir = ScratchDir::new("flat-journal");
    let record = record(&dir);
    seed_catalog_estate(&dir, &record, false);
    fs::write(record.directory.join("estate.sqlite-journal"), b"rollback journal fixture").unwrap();
    let before = snapshot(&dir, &record);
    assert_eq!(FlatLayoutMigration::prove_seeded_only(&record, OWNER, NOW),
        CandidateProof::Refused(ReclaimRefusal::Unreadable(format!(
            "a rollback journal sits beside the catalog estate at {}", record.database_path().display()))));
    assert_eq!(fs::read(record.directory.join("estate.sqlite-journal")).unwrap(), b"rollback journal fixture");
    assert_unchanged(&before, &dir, &record);
}

#[test]
fn proof_and_reclaim_refuse_foreign_sqlite_without_writes() {
    let dir = ScratchDir::new("flat-foreign");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    fs::create_dir_all(&record.directory).unwrap();
    let connection = rusqlite::Connection::open(record.database_path()).unwrap();
    connection.execute_batch("CREATE TABLE unrelated (id TEXT PRIMARY KEY, value TEXT); INSERT INTO unrelated VALUES ('one', 'foreign');").unwrap();
    connection.close().unwrap();
    let before = snapshot(&dir, &record);
    assert!(matches!(FlatLayoutMigration::prove_seeded_only(&record, OWNER, NOW),
        CandidateProof::Refused(ReclaimRefusal::Unreadable(_))));
    assert_unchanged(&before, &dir, &record);
    let outcome = FlatLayoutMigration::reclaim_default_slot(&dir, &record, Some(&mint_schema_upgrade_admission()),
        "flat-layout-tests", 1_700_000_000_000, Some(&backup(&dir))).unwrap();
    assert!(matches!(outcome, FlatLayoutReclaimOutcome::Refused { flat, catalog,
        reason: ReclaimRefusal::Unreadable(_) } if flat == dir.join("estate.sqlite") && catalog == record.database_path()));
    assert_unchanged(&before, &dir, &record);
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(dir.join("estate.vectors.vec")).unwrap(), b"estate.vectors.vec");
}

