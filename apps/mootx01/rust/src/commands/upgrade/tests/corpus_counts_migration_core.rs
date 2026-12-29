// codechi:test rit
use super::*;
use crate::test_support::ScratchDir;

/// REAL-PATH gate for the corpus-counts migration:
/// drives `corpus_counts_migration_core` — the exact estate
/// operations `mootx01 upgrade` runs — on a scratch SQLite estate seeded
/// with a POPULATED pre-v3 layout (ProviderVocabStorageTests precedent:
/// fresh-database tests do not reproduce the populated layout). The daemon
/// quiesce/restart wrapper is deliberately outside the core: a test must
/// never stop the machine-global daemon.
#[test]
fn corpus_counts_migration_core_clears_legacy_preserves_anchors_sets_latch() {
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use persistence_kit::types::TypedValue;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use uuid::Uuid;

    // Owned by the guard until the end of the body. It cleans the root up on a
    // pass and when an assert panics.
    let scratch = ScratchDir::new("mootx01-counts-mig");
    std::fs::create_dir_all(&scratch).unwrap();
    let estate = scratch.join("estate.sqlite");
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: estate.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    );

    // ── Seed a POPULATED pre-v3 layout ────────────────────────────────
    {
        let st: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg.clone()).unwrap());
        let schema = SchemaDeclaration::new(
            "MigTestSeed",
            1,
            vec![
                TableDeclaration::new(
                    "corpus_provider_counts",
                    vec![
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::text("model_version"),
                        ColumnDeclaration::blob("counts"),
                        ColumnDeclaration::int("doc_count"),
                        ColumnDeclaration::int("vocab_size"),
                    ],
                    vec!["model_id".to_string(), "model_version".to_string()],
                ),
                TableDeclaration::new(
                    "corpus_provider_vocab",
                    vec![
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::text("model_version"),
                        ColumnDeclaration::text("term"),
                        ColumnDeclaration::blob("vector"),
                    ],
                    vec!["model_id".to_string(), "model_version".to_string(), "term".to_string()],
                ),
                TableDeclaration::new(
                    "manifest",
                    vec![ColumnDeclaration::text("key"), ColumnDeclaration::text("value")],
                    vec!["key".to_string()],
                ),
            ],
        );
        st.open(&schema).unwrap();
        let rs = st.row_store();
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        row.insert("model_id".into(), TypedValue::Text("random-indexing-v1".into()));
        row.insert("model_version".into(), TypedValue::Text("1".into()));
        row.insert("counts".into(), TypedValue::Blob(b"legacy-serialized-counts".to_vec()));
        row.insert("doc_count".into(), TypedValue::Int(42));
        row.insert("vocab_size".into(), TypedValue::Int(17));
        rs.upsert("corpus_provider_counts", row, &["model_id".to_string(), "model_version".to_string()]).unwrap();
        for term in ["alpha", "beta"] {
            let mut v: BTreeMap<String, TypedValue> = BTreeMap::new();
            v.insert("model_id".into(), TypedValue::Text("random-indexing-v1".into()));
            v.insert("model_version".into(), TypedValue::Text("1".into()));
            v.insert("term".into(), TypedValue::Text(term.into()));
            v.insert("vector".into(), TypedValue::Blob(vec![1, 2, 3]));
            rs.upsert("corpus_provider_vocab", v, &["model_id".to_string(), "model_version".to_string(), "term".to_string()]).unwrap();
        }
        // Positive pre-state: the seed is POPULATED (falsification anchor —
        // an empty seed would make every later assertion vacuous).
        assert_eq!(rs.count("corpus_provider_vocab", None).unwrap(), 2);
        let _ = st.close();
    }

    let queue_cfg = cfg.queue_sibling("queue.sqlite").unwrap();
    {
        let queue = SqliteStorage::new(queue_cfg.clone()).unwrap();
        queuekit::persistencekit::PersistenceKitBackend::open_schema(&queue).unwrap();
        queue.close().unwrap();
        let BackendConfiguration::Sqlite { path, .. } = &queue_cfg.backend else { panic!("a SQLite queue") };
        let unstamped = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap()
            .execute("DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", []).unwrap();
        assert_eq!(unstamped, 1, "the queue is left on the old storage layout");
    }

    // ── Drive the REAL migration core ─────────────────────────────────
    let (vocab_deleted, counts_updated) =
        corpus_counts_migration_core(&cfg, &persistence_kit_schema_migrations::mint_schema_upgrade_admission(), 1_700_000_000_000).expect("core must succeed");
    assert_eq!(vocab_deleted, 2, "both legacy vocab rows must be deleted");
    assert_eq!(counts_updated, 1, "the counts blob row must be zeroed");

    // ── Post-state: legacy gone, anchors kept, latch set, job queued ──
    {
        let st: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg.clone()).unwrap());
        let rs = st.row_store();
        assert_eq!(rs.count("corpus_provider_vocab", None).unwrap(), 0, "legacy vocab rows must be gone");
        let rows = rs.query("corpus_provider_counts", None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        match rows[0].get("counts") {
            Some(TypedValue::Blob(b)) => assert!(b.is_empty(), "counts blob must be zeroed"),
            other => panic!("counts column wrong shape: {other:?}"),
        }
        assert_eq!(rows[0].get("doc_count"), Some(&TypedValue::Int(42)), "doc_count anchor preserved");
        assert_eq!(rows[0].get("vocab_size"), Some(&TypedValue::Int(17)), "vocab_size anchor preserved");
        let flag = rs
            .query(
                "manifest",
                Some(&StoragePredicate::Eq(
                    persistence_kit::types::Column::new("manifest", "key"),
                    TypedValue::Text("corpus_reindex_required".into()),
                )),
                &[],
                None,
                None,
            )
            .unwrap();
        assert_eq!(flag.len(), 1, "latch manifest flag must be set");
        assert_eq!(flag[0].get("value"), Some(&TypedValue::Text("1".into())));
        let _ = st.close();
    }
    // Queue sibling carries the reindex job.
    {
        let qst: Arc<dyn Storage> = Arc::new(SqliteStorage::new(queue_cfg).unwrap());
        assert_eq!(qst.current_schema_version_for("persistence-kit-layout").unwrap(), 1, "the queue's storage layout is upgraded");
        let jobs = qst.row_store().count("queuekit_jobs", None).unwrap();
        assert!(jobs >= 1, "the reindex job must be enqueued in the queue sibling");
        let _ = qst.close();
    }
}
