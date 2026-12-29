// codechi:test rit
//! Drain write timestamps: batch-scoped coverage/claims, per-job checkpoints,
//! and record-scoped vector filing. Exercise the public SQLite queue/drain path.

use crate::drain_time::{put, upsert, BATCH, FIRST, TEXT_A, TEXT_C};
use crate::scratch::ScratchDir;
use corpus_kit::{ContentIndexJob, CorpusContentChange, CorpusContentEngine, EmbeddingModelConfig};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use queuekit::drain_lease::DrainLease;
use std::sync::Arc;
use synapsekit::representation_claims::VectorRepresentationClaims;
use uuid::Uuid;

const REMOVE: i64 = 2_000_000;
const BATCH_DATE: &str = "1970-01-01T00:50:00.000Z";
const TEXT_B: &str = "copper lantern in the orchard";

fn open(path: &str) -> (Arc<dyn Storage>, Arc<CorpusContentEngine>) {
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.into(), busy_timeout_secs: 5.0 },
        ))
        .expect("open SQLite estate"),
    );
    let engine = Arc::new(
        CorpusContentEngine::standalone_on(
            Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("open standalone engine"),
    );
    (storage, engine)
}

// A future heartbeat keeps the mounted worker off this queue without sleeps;
// the explicit public drain claims the entire mixed batch in submission order.
fn hold_worker(scratch: &ScratchDir) -> DrainLease {
    let lease = DrainLease::new(
        scratch.path(), "encode", format!("pid-{}-drain-timestamp-test", std::process::id()),
    );
    assert!(lease.try_acquire(1e20), "hold encode lease");
    lease
}

fn remove(id: &str) -> ContentIndexJob {
    ContentIndexJob::from_change(&CorpusContentChange::Remove { id: id.into(), revision: 2 }, None)
}

// Read persisted TEXT columns, not an engine cache. May return no rows.
fn stored_text(path: &str, sql: &str, id: &str) -> Vec<String> {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization")
        .expect("open read-only estate");
    let mut statement = connection.prepare(sql).expect("prepare TEXT read");
    statement.query_map([id], |row| row.get(0)).expect("read TEXT column")
        .collect::<Result<Vec<String>, _>>().expect("decode persisted TEXT")
}

// Read persisted ISO8601 TEXT dates. Every read must find a row.
fn dates(path: &str, sql: &str, id: &str) -> Vec<String> {
    let values = stored_text(path, sql, id);
    assert!(!values.is_empty(), "no persisted dates for {id}");
    values
}

fn assert_dates(path: &str, sql: &str, id: &str, expected: &str) {
    let actual = dates(path, sql, id);
    assert!(actual.iter().all(|date| date == expected),
        "{id}: expected every persisted date {expected}, observed {actual:?}");
}

const COVERAGE: &str = "SELECT updated_at FROM corpus_provider_coverage WHERE content_id = ?1";
const CHECKPOINT: &str = "SELECT updated_at FROM corpus_index_state WHERE content_id = ?1";
const CLAIMS: &str = "SELECT claimed_at FROM vector_rep_claims WHERE consumer = ?1";
const VECTORS: &str = "SELECT filed_at FROM vectors WHERE item_id = ?1";

#[test]
fn mixed_remove_keeps_all_surviving_coverage_at_batch_time() {
    let scratch = ScratchDir::new("drain-coverage-time");
    let path = scratch.file("estate.sqlite3");
    let (storage, engine) = open(&path);
    let _lease = hold_worker(&scratch);
    engine.ingest(TEXT_B, "b", 20_000).expect("index independent removal target");
    put(&storage, "a", TEXT_A, 10_000);
    put(&storage, "c", TEXT_C, 30_000);
    engine.enqueue_change_batch(&[
        (upsert("a", TEXT_A), FIRST), (remove("b"), REMOVE), (upsert("c", TEXT_C), BATCH),
    ]).expect("enqueue mixed batch");
    assert_eq!(engine.drain_content_queue_once().expect("drain mixed batch"), 3);
    engine.drop_ingest_queue();

    assert_dates(&path, CHECKPOINT, "a", "1970-01-01T00:16:40.000Z");
    assert_dates(&path, CHECKPOINT, "b", "1970-01-01T00:33:20.000Z");
    assert_dates(&path, CHECKPOINT, "c", BATCH_DATE);
    assert_dates(&path, VECTORS, "a", "1970-01-01T00:00:10.000Z");
    assert_dates(&path, VECTORS, "c", "1970-01-01T00:00:30.000Z");
    assert_dates(&path, COVERAGE, "a", BATCH_DATE);
    assert_dates(&path, COVERAGE, "c", BATCH_DATE);
}

#[test]
fn recreated_claims_use_batch_time_when_latest_job_is_remove() {
    let scratch = ScratchDir::new("drain-claims-time");
    let path = scratch.file("estate.sqlite3");
    let (storage, engine) = open(&path);
    let _lease = hold_worker(&scratch);
    engine.ingest(TEXT_B, "b", 20_000).expect("index independent removal target");
    put(&storage, "a", TEXT_A, 10_000);
    VectorRepresentationClaims::new(Arc::clone(&storage))
        .release_all_claims("corpus").expect("release corpus claims through public API");
    // A last upsert at the maximum would refresh claimed_at and hide the gap.
    engine.enqueue_change_batch(&[(upsert("a", TEXT_A), FIRST), (remove("b"), BATCH)])
        .expect("enqueue batch ending in remove");
    assert_eq!(engine.drain_content_queue_once().expect("drain"), 2);
    engine.drop_ingest_queue();
    assert_dates(&path, CHECKPOINT, "a", "1970-01-01T00:16:40.000Z");
    assert_dates(&path, CLAIMS, "corpus", BATCH_DATE);
}

#[test]
fn direct_index_still_registers_claims_at_its_own_write_time() {
    let scratch = ScratchDir::new("direct-claims-time");
    let path = scratch.file("estate.sqlite3");
    let (storage, engine) = open(&path);
    put(&storage, "a", TEXT_A, 10_000);
    VectorRepresentationClaims::new(Arc::clone(&storage))
        .release_all_claims("corpus").expect("release corpus claims through public API");
    engine.index_content("a", FIRST).expect("direct index");
    assert_dates(&path, CLAIMS, "corpus", "1970-01-01T00:16:40.000Z");
}

/// The same timestamp rules on the optional standalone token-window policy.
/// Passage units replace and delete their durable rows record by record, so
/// their coverage write is immediate rather than parked for the batch flush;
/// it must still carry the batch instant, as Swift's drain coverage does.
#[cfg(feature = "standalone-passages")]
mod passages {
    use super::*;
    use corpus_kit::CorpusIndexUnitPolicy;

    // Eight whitespace tokens under a 4-token window with 1 token of overlap
    // give three passages per record (tokens 0-3, 3-6, 6-7), never the
    // whole-content fallback.
    const PASSAGE_A: &str = "harbour ferry and tide under grey northern skies";
    const PASSAGE_B: &str = "copper lantern in the orchard beside quiet walls";
    const PASSAGE_C: &str = "signal bridge over the meadow near old mills";

    const PASSAGE_IDS: &str = "SELECT passage_id FROM corpus_passages WHERE content_id = ?1";
    // Passage vector keys are `<content id>\u{1F}<revision>\u{1F}<start>\u{1F}<length>`.
    const PASSAGE_VECTOR_KEYS: &str =
        "SELECT DISTINCT item_id FROM vectors WHERE item_id LIKE ?1 || char(31) || '%'";
    const PASSAGE_VECTORS: &str =
        "SELECT filed_at FROM vectors WHERE item_id LIKE ?1 || char(31) || '%'";
    const WHOLE_CONTENT_VECTORS: &str = "SELECT item_id FROM vectors WHERE item_id = ?1";

    fn open_passages(path: &str) -> (Arc<dyn Storage>, Arc<CorpusContentEngine>) {
        let storage: Arc<dyn Storage> = Arc::new(
            SqliteStorage::new(EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path: path.into(), busy_timeout_secs: 5.0 },
            ))
            .expect("open SQLite estate"),
        );
        let engine = Arc::new(
            CorpusContentEngine::standalone_on_with_policy(
                Arc::clone(&storage),
                CorpusIndexUnitPolicy::TokenWindows { window_tokens: 4, overlap_tokens: 1 },
                vec![EmbeddingModelConfig::Deterministic],
            )
            .expect("open standalone passage engine"),
        );
        (storage, engine)
    }

    // The record is indexed as real passage units: at least two durable
    // passage rows, vector rows keyed by exactly those passages, and no
    // whole-content vector row.
    fn assert_passage_units(path: &str, id: &str) {
        let mut passages = stored_text(path, PASSAGE_IDS, id);
        let mut keys = stored_text(path, PASSAGE_VECTOR_KEYS, id);
        passages.sort();
        keys.sort();
        assert!(passages.len() >= 2, "{id}: expected several passages, observed {passages:?}");
        assert_eq!(keys, passages, "{id}: vector keys must be the record's passage keys");
        assert!(stored_text(path, WHOLE_CONTENT_VECTORS, id).is_empty(),
            "{id}: a passage engine wrote a whole-content vector row");
    }

    #[test]
    fn mixed_remove_keeps_passage_coverage_at_batch_time() {
        let scratch = ScratchDir::new("drain-passage-coverage-time");
        let path = scratch.file("estate.sqlite3");
        let (storage, engine) = open_passages(&path);
        let _lease = hold_worker(&scratch);
        engine.ingest(PASSAGE_B, "b", 20_000).expect("index independent removal target");
        assert_passage_units(&path, "b");
        put(&storage, "a", PASSAGE_A, 10_000);
        put(&storage, "c", PASSAGE_C, 30_000);
        engine.enqueue_change_batch(&[
            (upsert("a", PASSAGE_A), FIRST), (remove("b"), REMOVE), (upsert("c", PASSAGE_C), BATCH),
        ]).expect("enqueue mixed passage batch");
        assert_eq!(engine.drain_content_queue_once().expect("drain mixed passage batch"), 3);
        engine.drop_ingest_queue();

        assert_passage_units(&path, "a");
        assert_passage_units(&path, "c");
        assert!(stored_text(&path, PASSAGE_IDS, "b").is_empty(), "b: remove left passage rows");
        assert_dates(&path, CHECKPOINT, "a", "1970-01-01T00:16:40.000Z");
        assert_dates(&path, CHECKPOINT, "b", "1970-01-01T00:33:20.000Z");
        assert_dates(&path, CHECKPOINT, "c", BATCH_DATE);
        assert_dates(&path, PASSAGE_VECTORS, "a", "1970-01-01T00:00:10.000Z");
        assert_dates(&path, PASSAGE_VECTORS, "c", "1970-01-01T00:00:30.000Z");
        assert_dates(&path, COVERAGE, "a", BATCH_DATE);
        assert_dates(&path, COVERAGE, "c", BATCH_DATE);
    }

    #[test]
    fn direct_passage_index_keeps_coverage_at_its_own_write_time() {
        let scratch = ScratchDir::new("direct-passage-coverage-time");
        let path = scratch.file("estate.sqlite3");
        let (storage, engine) = open_passages(&path);
        put(&storage, "a", PASSAGE_A, 10_000);
        engine.index_content("a", FIRST).expect("direct passage index");
        assert_passage_units(&path, "a");
        assert_dates(&path, CHECKPOINT, "a", "1970-01-01T00:16:40.000Z");
        assert_dates(&path, PASSAGE_VECTORS, "a", "1970-01-01T00:00:10.000Z");
        assert_dates(&path, COVERAGE, "a", "1970-01-01T00:16:40.000Z");
    }
}
