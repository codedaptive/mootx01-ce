use super::*;
use persistence_kit::{load_install_key, InstallKeySource};

#[test]
fn reclaim_requires_admission_before_any_effect() {
    let dir = ScratchDir::new("flat-reclaim-admission");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    write(&record.directory, &["estate.sqlite"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    let before = snapshot(&dir, &record);
    assert!(matches!(FlatLayoutMigration::reclaim_default_slot(&dir, &record, None,
        OWNER, NOW, Some(&backup(&dir))), Err(FlatLayoutMigrationError::NotAdmitted(_))));
    assert_unchanged(&before, &dir, &record);
}

#[test]
fn reclaim_refuses_user_content_without_changing_either_layout() {
    let dir = ScratchDir::new("flat-reclaim-content");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    seed_catalog_estate(&dir, &record, true);
    let before = snapshot(&dir, &record);
    let outcome = FlatLayoutMigration::reclaim_default_slot(&dir, &record,
        Some(&mint_schema_upgrade_admission()), OWNER, NOW, Some(&backup(&dir))).unwrap();
    match outcome {
        FlatLayoutReclaimOutcome::Refused { flat, catalog, reason } => {
            assert_eq!(flat, dir.join("estate.sqlite"));
            assert_eq!(catalog, record.database_path());
            assert_eq!(reason, ReclaimRefusal::UserContent("a room 'Agentic Memory/notes' outside the seeded charter rooms".into()));
            assert_eq!(reason.to_string(), "the catalog estate holds a room 'Agentic Memory/notes' outside the seeded charter rooms");
        }
        other => panic!("expected user-content refusal, got {other:?}"),
    }
    assert_unchanged(&before, &dir, &record);
    assert_eq!(fs::read(dir.join("db.key")).unwrap(), [0x41; 32]);
    let drawers = catalog_drawers(&dir, &record);
    assert_eq!(drawers.len(), 8);
    assert!(drawers.iter().any(|drawer| drawer.added_by == "the-user" && drawer.content == "a note the user wrote"));
    assert!(!record.vectors_path().exists() || fs::read(record.vectors_path()).unwrap() != b"estate.vectors.vec");
}

rows!(reclaim_retires_seeded_candidate;
    reclaim_retires_charter_only_candidate: false,
    reclaim_retires_candidate_key_and_backup_before_moving_flat_key: true,
);

fn reclaim_retires_seeded_candidate(keyed: bool) {
    let dir = ScratchDir::new("flat-reclaim-seeded");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    seed_catalog_estate(&dir, &record, false);
    if keyed {
        fs::write(record.directory.join("db.key"), [0x42; 32]).unwrap();
        let loaded = load_install_key(&record.directory, &backup(&dir)).unwrap();
        assert_eq!(loaded.key, [0x42; 32]);
        assert_eq!(loaded.source, InstallKeySource::KeyFile);
        assert_eq!(fs::read_dir(dir.join("backup")).unwrap().count(), 1);
        fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    }
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::Refused { flat: dir.join("estate.sqlite"), catalog: record.database_path() });
    assert_eq!(FlatLayoutMigration::prove_seeded_only(&record, OWNER, NOW),
        CandidateProof::SeededOnly);
    let expected_retired: Vec<&str> = ["estate.json", "estate.pid", "estate.sqlite", "estate.sqlite-wal",
        "estate.sqlite-shm", "estate.queue.sqlite", "estate.queue.sqlite-wal", "estate.queue.sqlite-shm",
        "estate.vectors.vec", "encode.drain.lease", "no-encrypt"]
        .into_iter().filter(|name| record.directory.join(name).exists()).collect();
    assert!(expected_retired.contains(&"estate.sqlite"));
    let outcome = FlatLayoutMigration::reclaim_default_slot(&dir, &record,
        Some(&mint_schema_upgrade_admission()), OWNER, NOW, Some(&backup(&dir))).unwrap();
    match outcome {
        FlatLayoutReclaimOutcome::Reclaimed { retired, moved } => {
            assert_eq!(retired, expected_retired);
            assert_eq!(moved, vec!["estate.vectors.vec".to_string(), "estate.sqlite".to_string()]);
        }
        other => panic!("expected reclaimed, got {other:?}"),
    }
    assert_eq!(fs::read(record.database_path()).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(record.vectors_path()).unwrap(), b"estate.vectors.vec");
    assert!(!FlatLayoutMigration::pending(&dir));
    assert!(!dir.join("estate.sqlite").exists());
    if keyed {
        assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x41; 32]);
        assert!(!dir.join("db.key").exists());
        assert_eq!(fs::read_dir(dir.join("backup")).unwrap().count(), 0);
        let loaded = load_install_key(&record.directory, &backup(&dir)).unwrap();
        assert_eq!(loaded.key, [0x41; 32]);
        assert_eq!(loaded.source, InstallKeySource::KeyFile);
    } else {
        assert!(!record.directory.join("db.key").exists());
    }
}

#[test]
fn reclaim_stops_before_the_move_when_the_candidate_key_stays() {
    let dir = ScratchDir::new("flat-reclaim-key-stays");
    let record = record(&dir);
    write(&dir, &["estate.sqlite"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    seed_catalog_estate(&dir, &record, false);
    fs::write(record.directory.join("db.key"), [0x42; 32]).unwrap();
    write(&record.directory, &["stray.txt"]);
    match FlatLayoutMigration::reclaim_default_slot(&dir, &record,
        Some(&mint_schema_upgrade_admission()), OWNER, NOW, Some(&backup(&dir))) {
        Err(FlatLayoutMigrationError::Io { path, .. }) => assert_eq!(path, record.directory.join("db.key")),
        other => panic!("expected the key disposal to stop the reclaim, got {other:?}"),
    }
    assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x42; 32]);
    assert_eq!(fs::read(record.directory.join("stray.txt")).unwrap(), b"stray.txt");
    assert!(!record.database_path().exists());
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(dir.join("db.key")).unwrap(), [0x41; 32]);
}

#[test]
fn reclaim_refuses_unreadable_candidate_without_writes() {
    let dir = ScratchDir::new("flat-reclaim-unreadable");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    write(&record.directory, &["estate.sqlite"]);
    let outcome = FlatLayoutMigration::reclaim_default_slot(&dir, &record, Some(&mint_schema_upgrade_admission()),
        "flat-layout-tests", 1_700_000_000_000, Some(&backup(&dir))).unwrap();
    assert!(matches!(outcome, FlatLayoutReclaimOutcome::Refused { flat, catalog,
        reason: ReclaimRefusal::Unreadable(_) } if flat == dir.join("estate.sqlite") && catalog == record.database_path()));
    assert_eq!(fs::read(record.database_path()).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(dir.join("estate.vectors.vec")).unwrap(), b"estate.vectors.vec");
}
