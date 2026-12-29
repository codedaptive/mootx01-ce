// codechi:test rit
use super::*;
use crate::test_support::ScratchDir;

/// Regression guard: after `corpus_counts_migration_core` runs, every
/// `corpus_provider_counts` row must carry the invalidation sentinel, and the
/// migration's own read-back gate must confirm this — i.e. the function must
/// succeed (not Err) after writing the sentinel.
///
/// This test proves the gate FIRES in the success path: the migration writes
/// the sentinel, reads it back, confirms each row satisfies `is_invalidated_counts`,
/// and returns Ok. It pins the observed shape: SqliteStorage
/// returns an empty blob as TypedValue::Blob(vec![]) — the gate encodes exactly
/// this shape.
///
/// Cannot construct a case where a row is left in an uninterpretable shape
/// without bypassing SqliteStorage itself (the write+read loop is deterministic
/// for the blob type). The success path is therefore the observable gate: the
/// migration does not Err, and the read-back rows satisfy is_invalidated_counts.
#[test]
fn corpus_counts_migration_gate_verifies_sentinel_on_every_row() {
    use corpus_kit::corpus_provider_counts_store::is_invalidated_counts;
    use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use persistence_kit::types::TypedValue;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use uuid::Uuid;

    // Owned by the guard until the end of the body. It cleans the root up on a
    // pass and when an assert panics.
    let scratch = ScratchDir::new("mootx01-counts-mig-gate");
    std::fs::create_dir_all(&scratch).unwrap();
    let estate = scratch.join("estate.sqlite");
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: estate.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    );

    // Seed two counts rows with non-empty legacy blobs, so the gate has something
    // real to verify (two rows exercise the loop, not just the 0-or-1 case).
    {
        let st: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg.clone()).unwrap());
        let schema = SchemaDeclaration::new(
            "GateSeed",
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
        for (mid, mv, blob, doc, vocab) in [
            ("ppmi-v1", "1", b"ppmi-legacy-bytes" as &[u8], 100i64, 500i64),
            ("ri-v1", "1", b"ri-legacy-bytes", 200, 800),
        ] {
            let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
            row.insert("model_id".into(), TypedValue::Text(mid.into()));
            row.insert("model_version".into(), TypedValue::Text(mv.into()));
            row.insert("counts".into(), TypedValue::Blob(blob.to_vec()));
            row.insert("doc_count".into(), TypedValue::Int(doc));
            row.insert("vocab_size".into(), TypedValue::Int(vocab));
            rs.upsert(
                "corpus_provider_counts",
                row,
                &["model_id".to_string(), "model_version".to_string()],
            )
            .unwrap();
        }
        // Falsification anchor: pre-state must have non-empty blobs.
        let rows = rs.query("corpus_provider_counts", None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 2, "seed must have two rows");
        for row in &rows {
            match row.get("counts") {
                Some(TypedValue::Blob(b)) => {
                    assert!(!b.is_empty(), "seed blobs must be non-empty (pre-state)");
                }
                other => panic!("unexpected counts shape in seed: {other:?}"),
            }
        }
        let _ = st.close();
    }

    // Drive the migration — the read-back gate is embedded in the core.
    // If the gate rejects any row, the core returns Err and this test panics.
    let (_, counts_updated) =
        corpus_counts_migration_core(&cfg, &persistence_kit_schema_migrations::mint_schema_upgrade_admission(), 1_700_000_000_001).expect(
            "migration must succeed: read-back gate must confirm sentinel on every row",
        );
    assert_eq!(counts_updated, 2, "both counts rows must be updated");

    // Independently verify the post-state: every row now satisfies is_invalidated_counts.
    // This is the same check the gate performs internally; doing it here makes the
    // observation explicit in the test output.
    {
        let st: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg.clone()).unwrap());
        let rs = st.row_store();
        let rows = rs.query("corpus_provider_counts", None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 2, "both rows must survive (anchors preserved)");
        for row in &rows {
            match row.get("counts") {
                Some(TypedValue::Blob(b)) => {
                    // Observed read-back shape: TypedValue::Blob(vec![]) for an empty blob.
                    // This is the empirical confirmation that is_invalidated_counts matches
                    // what SqliteStorage actually returns.
                    assert!(
                        is_invalidated_counts(b),
                        "every row must satisfy is_invalidated_counts after migration; \
                         got blob of len {}",
                        b.len()
                    );
                }
                other => panic!("unexpected counts shape after migration: {other:?}"),
            }
        }
        let _ = st.close();
    }
}

/// Regression guard: a normal migration (populated estate) leaves all anchors
/// intact and sets the reindex latch. No error from the read-back gate.
/// Complements `corpus_counts_migration_core_clears_legacy_preserves_anchors_sets_latch`
/// by asserting the gate's presence does not interfere with the success path.
#[test]
fn corpus_counts_migration_gate_does_not_interfere_with_normal_migration() {
    use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use persistence_kit::types::TypedValue;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use uuid::Uuid;

    // Owned by the guard until the end of the body. It cleans the root up on a
    // pass and when an assert panics.
    let scratch = ScratchDir::new("mootx01-counts-mig-nointerfer");
    std::fs::create_dir_all(&scratch).unwrap();
    let estate = scratch.join("estate.sqlite");
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: estate.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    );

    {
        let st: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg.clone()).unwrap());
        let schema = SchemaDeclaration::new(
            "NormalSeed",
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
        row.insert("model_id".into(), TypedValue::Text("nmf-v1".into()));
        row.insert("model_version".into(), TypedValue::Text("1".into()));
        row.insert("counts".into(), TypedValue::Blob(b"nmf-legacy-counts".to_vec()));
        row.insert("doc_count".into(), TypedValue::Int(77));
        row.insert("vocab_size".into(), TypedValue::Int(333));
        rs.upsert(
            "corpus_provider_counts",
            row,
            &["model_id".to_string(), "model_version".to_string()],
        )
        .unwrap();
        let _ = st.close();
    }

    // Must succeed — the gate must not reject a cleanly-written sentinel.
    let result = corpus_counts_migration_core(&cfg, &persistence_kit_schema_migrations::mint_schema_upgrade_admission(), 1_700_000_000_002);
    assert!(
        result.is_ok(),
        "normal migration must succeed even with the read-back gate present: {result:?}"
    );
    let (vocab_deleted, counts_updated) = result.unwrap();
    assert_eq!(vocab_deleted, 0, "no legacy vocab rows to delete");
    assert_eq!(counts_updated, 1, "one counts row updated");

    // Anchors preserved.
    {
        let st: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg.clone()).unwrap());
        let rows = st
            .row_store()
            .query("corpus_provider_counts", None, &[], None, None)
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("doc_count"), Some(&TypedValue::Int(77)), "doc_count preserved");
        assert_eq!(
            rows[0].get("vocab_size"),
            Some(&TypedValue::Int(333)),
            "vocab_size preserved"
        );
        let _ = st.close();
    }
}
