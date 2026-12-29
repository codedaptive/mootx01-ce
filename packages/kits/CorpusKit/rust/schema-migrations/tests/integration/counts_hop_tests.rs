use crate::counts_support::{counts_store_at, counts_store_without_manifest};
use crate::refusing_queue_backend::RefusingQueueBackend;
use crate::support::{database_bytes, raw_estate_connection, sqlite_rows};
use crate::upgrade_support::{upgrade_queue, UPGRADE_NOW};
use corpus_kit::{CorpusKitError, EmbeddingModelConfig};
use corpus_kit_schema_migrations::{upgrade_corpus_schema, CorpusSchemaUpgradeError};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use queuekit::{QueueKit, StreamId};
use rusqlite::types::Value::{Blob, Integer, Text};
use std::sync::Arc;

#[test]
fn counts_below_4_are_invalidated_with_one_reindex_owed() {
    for stored in [1, 2, 3, 4] {
        let (scratch, storage) = counts_store_at(stored);
        let path = scratch.file("estate.sqlite3");
        let queue = upgrade_queue();
        let before = database_bytes(&path);
        for _ in 0..2 {
            upgrade_corpus_schema(Arc::clone(&storage), Some(&mint_schema_upgrade_admission()), &queue,
                &[EmbeddingModelConfig::Deterministic], UPGRADE_NOW).unwrap();
        }
        let current = stored == 4;
        assert_eq!(database_bytes(&path) == before, current, "{stored}: database bytes");
        assert_eq!(storage.current_schema_version_for("CorpusKitCounts").unwrap(), 4, "{stored}");

        let conn = raw_estate_connection(&scratch, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY);
        let [lsa, random] = if current { [vec![7], vec![42]] } else { [vec![], vec![]] };
        assert_eq!(
            sqlite_rows(&conn, "SELECT model_id, counts, doc_count, vocab_size FROM corpus_provider_counts ORDER BY model_id"),
            [
                vec![Text("lsa-v1".into()), Blob(lsa), Integer(7), Integer(9)],
                vec![Text("random-indexing-v1".into()), Blob(random), Integer(42), Integer(17)],
            ],
            "{stored}"
        );
        let vocabulary = if current { vec![vec![Text("harbour".into())]] } else { vec![] };
        assert_eq!(sqlite_rows(&conn, "SELECT term FROM corpus_provider_vocab"), vocabulary, "{stored}");

        let latch = if current { vec![] } else { vec![vec![Text("corpus_reindex_required".into()), Text("1".into())]] };
        assert_eq!(sqlite_rows(&conn, "SELECT key, value FROM manifest"), latch, "{stored}");
        let owed: Vec<_> = queue.live_jobs(&StreamId("reindex".into())).unwrap()
            .into_iter().map(|job| job.payload).collect();
        let expected = if current { vec![] } else { vec![br#"{"kind":"full_reindex"}"#.to_vec()] };
        assert_eq!(owed, expected, "{stored}");
        assert_eq!(queue.pending_count().unwrap(), expected.len(), "{stored}");
    }
}

#[test]
fn standalone_counts_upgrade_without_manifest_queues_one_reindex() {
    let (scratch, storage) = counts_store_without_manifest(3);
    assert!(!storage.table_exists("manifest").unwrap());
    let queue = upgrade_queue();
    for pass in 1..=2 {
        let result = upgrade_corpus_schema(Arc::clone(&storage), Some(&mint_schema_upgrade_admission()),
            &queue, &[EmbeddingModelConfig::Deterministic], UPGRADE_NOW);
        assert!(result.is_ok(), "upgrade pass {pass}: {result:?}");
        assert_eq!(storage.current_schema_version_for("CorpusKitCounts").unwrap(), 4);
        let conn = raw_estate_connection(&scratch, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY);
        assert_eq!(sqlite_rows(&conn, "SELECT model_id, counts FROM corpus_provider_counts ORDER BY model_id"), [
            vec![Text("lsa-v1".into()), Blob(vec![])],
            vec![Text("random-indexing-v1".into()), Blob(vec![])],
        ]);
        let jobs = queue.live_jobs(&StreamId("reindex".into())).unwrap();
        assert_eq!(jobs.len(), 1, "upgrade pass {pass}");
        assert_eq!(jobs[0].payload, br#"{"kind":"full_reindex"}"#.to_vec());
        assert!(!storage.table_exists("manifest").unwrap());
    }
}

#[test]
fn standalone_counts_upgrade_without_manifest_refuses_when_not_queued() {
    let (scratch, storage) = counts_store_without_manifest(3);
    let conn = raw_estate_connection(&scratch, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY);
    let counts = sqlite_rows(&conn, "SELECT * FROM corpus_provider_counts ORDER BY model_id");
    let vocabulary = sqlite_rows(&conn, "SELECT * FROM corpus_provider_vocab ORDER BY model_id, term");
    let result = upgrade_corpus_schema(Arc::clone(&storage), Some(&mint_schema_upgrade_admission()),
        &QueueKit::new(RefusingQueueBackend), &[EmbeddingModelConfig::Deterministic], UPGRADE_NOW);
    assert!(matches!(result, Err(CorpusSchemaUpgradeError::Corpus(CorpusKitError::StoreUnavailable(ref reason)))
        if reason == "corpus migrate counts: the counts rebuild could not be queued"), "{result:?}");
    assert_eq!(storage.current_schema_version_for("CorpusKitCounts").unwrap(), 3);
    assert_eq!(sqlite_rows(&conn, "SELECT * FROM corpus_provider_counts ORDER BY model_id"), counts);
    assert_eq!(sqlite_rows(&conn, "SELECT * FROM corpus_provider_vocab ORDER BY model_id, term"), vocabulary);
    assert!(!storage.table_exists("manifest").unwrap());
}

#[test]
fn counts_are_kept_when_the_rebuild_is_not_queued() {
    let (scratch, storage) = counts_store_at(3);
    let path = scratch.file("estate.sqlite3");
    let before = database_bytes(&path);
    let result = upgrade_corpus_schema(Arc::clone(&storage), Some(&mint_schema_upgrade_admission()),
        &QueueKit::new(RefusingQueueBackend), &[EmbeddingModelConfig::Deterministic], UPGRADE_NOW);
    assert!(matches!(result, Err(CorpusSchemaUpgradeError::Corpus(CorpusKitError::StoreUnavailable(ref reason)))
        if reason == "corpus migrate counts: the counts rebuild could not be queued"), "{result:?}");
    assert_eq!(storage.current_schema_version_for("CorpusKitCounts").unwrap(), 3);
    assert_eq!(database_bytes(&path), before);
}
