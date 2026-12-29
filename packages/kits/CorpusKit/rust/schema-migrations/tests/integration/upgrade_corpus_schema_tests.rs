use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite as sqlite;
use crate::support::*;
use crate::upgrade_support::*;
use corpus_kit::{BundleStore, Corpus, CorpusContentEngine, CorpusContentSource, CorpusDocumentStore,
    CorpusKitError, EmbeddingModelConfig};
use corpus_kit_schema_migrations::{upgrade_corpus_schema, CorpusSchemaUpgradeError};
use persistence_kit::{inmemory::InMemoryStorage, SchemaDeclaration};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use std::sync::{Arc, atomic::Ordering};
use synapsekit::{VectorRepresentationClaims, VectorStore};
use uuid::Uuid;

#[test]
fn corpus_migrate_brings_an_older_store_current_then_changes_nothing() {
    let rows: [(&str, &str); 2] = [
        ("migrate-counts", "UPDATE _storagekit_migrations SET version = 3 WHERE kit_id = 'CorpusKitCounts'"),
        ("migrate-vector-id", "UPDATE _storagekit_migrations SET kit_id = 'VectorKit' WHERE kit_id = 'SynapseKit'"),
    ];
    for (tag, lower) in rows {
        let scratch = ScratchDir::new(tag);
        let path = current_corpus_store(&scratch);
        run_sql(&path, lower);
        let storage = sqlite(&path);
        declare_manifest(storage.as_ref());
        upgrade(storage).expect("migrate");
        let mut expected = expected_corpus_ledger();
        expected.push(("UpgradeCountsManifest".into(), 1));
        expected.sort();
        assert_eq!(corpus_ledger(&path), expected, "{tag}: no claims or mode ledger is added");
        drop(open_corpus(&path).expect("open after migrate"));
        let current = snapshot(&path);
        upgrade(sqlite(&path)).expect("migrate again");
        assert_eq!(snapshot(&path), current, "{tag}: migrate on a current store changed it");
    }
}

#[test]
fn corpus_migrate_brings_an_attached_store_current() {
    let scratch = ScratchDir::new("migrate-attached");
    let path = current_store(&scratch, open_attached);
    sqlite(&path).migrate(&SchemaDeclaration::new("CorpusKit", 4, vec![])).expect("retired copy-lane row");
    let current = corpus_ledger(&path);
    run_sql(&path, "UPDATE _storagekit_migrations SET version = 4 WHERE kit_id = 'CorpusKitIndexState'");
    raw(&path).execute("DROP INDEX idx_corpus_index_state_shared_rows_retained", []).unwrap();
    upgrade(sqlite(&path)).expect("migrate");
    assert_eq!(corpus_ledger(&path), current);
    let (_, ddl) = crate::shared_rows_retained_index::index_entry(
        &raw(&path), crate::shared_rows_retained_index::INDEX_NAME,
    ).unwrap();
    assert!(ddl.unwrap().contains(crate::shared_rows_retained_index::WHERE_FRAGMENT));
    drop(open_attached(&path).expect("open after migrate"));
}

#[test]
fn corpus_migrate_brings_a_standalone_store_current() {
    let scratch = ScratchDir::new("migrate-standalone");
    let path = current_store(&scratch, open_standalone);
    let current = corpus_ledger(&path);
    run_sql(&path, "UPDATE _storagekit_migrations SET version = 4 WHERE kit_id = 'CorpusKitIndexState'");
    raw(&path).execute("DROP INDEX idx_corpus_index_state_shared_rows_retained", []).unwrap();
    upgrade(sqlite(&path)).expect("migrate");
    assert_eq!(corpus_ledger(&path), current);
    let (_, ddl) = crate::shared_rows_retained_index::index_entry(
        &raw(&path), crate::shared_rows_retained_index::INDEX_NAME,
    ).unwrap();
    assert!(ddl.unwrap().contains(crate::shared_rows_retained_index::WHERE_FRAGMENT));
    drop(open_standalone(&path).expect("open after migrate"));
    let reopened = snapshot(&path);
    upgrade(sqlite(&path)).expect("migrate again");
    assert_eq!(snapshot(&path), reopened, "migrate on a current standalone store changed it");
}

#[test]
fn corpus_migrate_refuses_an_empty_model_list() {
    let result = upgrade_corpus_schema(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())), Some(&mint_schema_upgrade_admission()), &upgrade_queue(), &[], UPGRADE_NOW);
    assert!(matches!(result, Err(CorpusSchemaUpgradeError::Corpus(CorpusKitError::InvalidConfiguration(_)))), "{result:?}");
}

#[test]
fn corpus_migrate_keeps_generation_and_moves_the_ledger_row() {
    let (storage, _dir) = legacy_sqlite_estate();
    assert_eq!(version(storage.as_ref(), VectorStore::FORMER_KIT_IDS[0]), VectorStore::schema_declaration().version);

    upgrade(Arc::clone(&storage)).expect("migrate");
    let _corpus =
        Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open");

    assert_eq!(vector_state(storage.as_ref()), (1, 3));
    assert_eq!(
        version(storage.as_ref(), VectorStore::KIT_ID),
        VectorStore::schema_declaration().version
    );
    assert_eq!(version(storage.as_ref(), VectorStore::FORMER_KIT_IDS[0]), 0);
}

#[test]
fn corpus_migrate_moves_both_ledger_rows_for_the_content_engine() {
    let (storage, _dir) = legacy_sqlite_estate();
    assert_eq!(
        version(storage.as_ref(), VectorRepresentationClaims::FORMER_KIT_IDS[0]),
        1
    );

    upgrade(Arc::clone(&storage)).expect("migrate");
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let _engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        standalone_config(),
        store as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("open engine");

    assert_eq!(vector_state(storage.as_ref()), (1, 3));
    assert_eq!(
        version(storage.as_ref(), VectorStore::KIT_ID),
        VectorStore::schema_declaration().version
    );
    assert_eq!(version(storage.as_ref(), VectorStore::FORMER_KIT_IDS[0]), 0);
    assert_eq!(
        version(storage.as_ref(), VectorRepresentationClaims::KIT_ID),
        VectorRepresentationClaims::schema_declaration().version
    );
    assert_eq!(
        version(storage.as_ref(), VectorRepresentationClaims::FORMER_KIT_IDS[0]),
        0
    );
}

#[test]
fn stored_version_3_migrates_to_5() {
    use rusqlite::types::Value::Integer;
    for (tag, populated, stamped, count) in [
        ("v3-empty", false, false, 0), ("v3-populated", true, false, 2), ("v3-stamped", true, true, 2),
    ] {
        let (scratch, storage) = schema_test_storage(tag);
        legacy_v3(storage.as_ref(), populated);
        if stamped {
            let db = raw_estate_connection(&scratch, rusqlite::OpenFlags::default());
            for column in ["physical_time", "logical_count", "node_id"] {
                db.execute(&format!("ALTER TABLE chunks ADD COLUMN {column} INTEGER NOT NULL DEFAULT 0"), []).unwrap();
            }
        } else {
            assert_v3_columns_unchanged(&scratch);
        }
        let mut before = sqlite_snapshot(&scratch);
        if stamped {
            for row in before.get_mut("rows:chunks").unwrap() {
                assert_eq!(row.split_off(10), [Integer(0), Integer(0), Integer(0)]);
            }
        }
        assert_eq!(before["rows:chunks"].len(), count);
        assert_eq!(before["rows:corpus_metadata"].len(), count);
        assert_eq!(storage.current_schema_version_for("CorpusKit").unwrap(), 3);
        upgrade_at(Arc::clone(&storage), 1_700_000_000_000).unwrap();
        assert_eq!(storage.current_schema_version_for("CorpusKit").unwrap(), 5);
        let conn = raw_estate_connection(&scratch, rusqlite::OpenFlags::default());
        assert_eq!(sqlite_columns(&conn, "PRAGMA index_info(idx_chunks_hlc)"), ["physical_time", "logical_count", "node_id", "id"]);
        let stamps = sqlite_rows(&conn, "SELECT physical_time, logical_count, node_id FROM chunks ORDER BY source_id");
        let expected = [
            vec![Integer(1_099_511_627_777), Integer(0), Integer(1)],
            vec![Integer(1_099_511_627_778), Integer(0), Integer(1)],
        ];
        assert_eq!(stamps, expected[..count]);
        assert_eq!(sqlite_rows(&conn, "SELECT id, source_id, start_offset, length, text, hlc, metadata, created_at, ext, content_hash FROM chunks ORDER BY source_id"), before["rows:chunks"]);
        assert_eq!(sqlite_snapshot(&scratch)["rows:corpus_metadata"], before["rows:corpus_metadata"]);
    }
}

#[test]
fn stored_version_3_fill_failure_rolls_back() {
    let (scratch, storage) = schema_test_storage("v3-corrupt");
    legacy_v3(storage.as_ref(), true);
    let conn = raw_estate_connection(&scratch, rusqlite::OpenFlags::default());
    assert_eq!(conn.execute("UPDATE chunks SET id = 'bad-uuid' WHERE source_id = 'drawer-legacy-2'", []).unwrap(), 1);
    let before = sqlite_snapshot(&scratch);
    let result = upgrade_at(Arc::clone(&storage), 1_700_000_000_000);
    assert!(matches!(result, Err(CorpusSchemaUpgradeError::Corpus(CorpusKitError::StoreUnavailable(ref detail)))
        if detail.starts_with("corpus migrate CorpusKit: ") && detail.contains("bad-uuid")), "{result:?}");
    assert_eq!(storage.current_schema_version_for("CorpusKit").unwrap(), 3);
    assert_v3_columns_unchanged(&scratch);
    assert_eq!(sqlite_snapshot(&scratch), before);
}

#[test]
fn stored_version_4_is_left_alone_by_the_upgrade_and_refused_by_an_opener() {
    let (scratch, storage) = schema_test_storage("v4-retired");
    storage.migrate(&SchemaDeclaration::new("CorpusKit", 4, vec![])).unwrap();
    let path = scratch.file("estate.sqlite3");
    let before = database_bytes(&path);
    upgrade(Arc::clone(&storage)).unwrap();
    assert_eq!(database_bytes(&path), before);
    let refused = BundleStore::open(Arc::clone(&storage)).err();
    assert_eq!(refused, Some(CorpusKitError::MigrationRequired { stored: 4, required: 5 }));
    assert_eq!(database_bytes(&path), before);
}

#[test]
fn migrate_on_current_is_noop() {
    for profile in ["bundle", "attached", "both", "standalone"] {
        let scratch = ScratchDir::new(profile);
        let path = scratch.file("estate.sqlite3");
        if matches!(profile, "attached" | "both") {
            drop(open_attached(&path).unwrap());
        }
        if matches!(profile, "bundle" | "both") {
            drop(open_corpus(&path).unwrap());
        }
        if profile == "standalone" {
            drop(open_standalone(&path).unwrap());
        }
        let probe = Arc::new(LedgerProbe { storage: sqlite(&path), reads: 0.into() });
        let before = snapshot(&path);
        let bytes = database_bytes(&path);
        upgrade(probe.clone()).unwrap();
        assert!(probe.reads.load(Ordering::Relaxed) > 0);
        assert_eq!(database_bytes(&path), bytes);
        assert_eq!(snapshot(&path), before);
    }
}

#[test]
fn refuses_without_admission() {
    let (scratch, storage) = schema_test_storage("not-admitted");
    legacy_v3(storage.as_ref(), true);
    let path = scratch.file("estate.sqlite3");
    let before = database_bytes(&path);
    let probe = Arc::new(LedgerProbe { storage, reads: 0.into() });
    for models in [&[EmbeddingModelConfig::Deterministic][..], &[]] {
        let error = upgrade_corpus_schema(probe.clone(), None, &upgrade_queue(), models, UPGRADE_NOW).unwrap_err();
        assert!(matches!(error, CorpusSchemaUpgradeError::NotAdmitted(_)));
        assert_eq!(error.to_string(), "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade");
    }
    assert_eq!(probe.reads.load(Ordering::Relaxed), 0);
    assert_eq!(database_bytes(&path), before);
    assert_eq!(version(probe.storage.as_ref(), "CorpusKit"), 3);
}

#[test]
fn rows_under_both_ids_are_left_in_place_by_migrate() {
    let (storage, _dir) = conflicted_sqlite_estate();
    upgrade(storage.clone()).unwrap();
    for (id, stamp) in [("VectorKit", 7), ("SynapseKit", 7), ("VectorKitClaims", 1), ("SynapseKitClaims", 1)] {
        assert_eq!(version(storage.as_ref(), id), stamp);
    }
    assert_eq!(vector_state(storage.as_ref()), (1, 3));
}

#[cfg(feature = "standalone-passages")]
#[test]
fn standalone_upgrade_respects_the_bound_passage_policy() {
    use corpus_kit::{standalone_declaration, CorpusIndexConfigurationStore, CorpusIndexUnitPolicy};
    use corpus_kit_schema_migrations::legacy_profiles::legacy_standalone_profile;
    let windows = CorpusIndexUnitPolicy::TokenWindows { window_tokens: 64, overlap_tokens: 8 };
    for (policy, passages) in [(windows, true), (CorpusIndexUnitPolicy::WholeContent, false)] {
        let scratch = ScratchDir::new("bound-passages");
        let path = scratch.file("estate.sqlite3");
        let mut previous = legacy_standalone_profile(false);
        let current = previous.version;
        previous.version -= 1;
        previous.migrations.clear();
        previous.indices.retain(|index| index.name != crate::shared_rows_retained_index::INDEX_NAME);
        let storage = sqlite(&path);
        storage.migrate(&previous).unwrap();
        CorpusIndexConfigurationStore::new(storage.clone()).bind(policy).unwrap();
        assert_eq!(version(storage.as_ref(), "CorpusKitStandalone"), current - 1);
        assert!(!storage.table_exists("corpus_passages").unwrap());
        drop(storage);

        let reopened = sqlite(&path);
        upgrade(reopened.clone()).unwrap();
        assert_eq!(version(reopened.as_ref(), "CorpusKitStandalone"), current);
        assert_eq!(reopened.table_exists("corpus_passages").unwrap(), passages);
        reopened.open_existing(&standalone_declaration()).unwrap();
    }
}
