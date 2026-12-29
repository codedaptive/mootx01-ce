// Crash recovery reclaim tests, one subject per child module (declared at the end of this file).
//! crash_recovery_reclaim_tests
//! On-mount crash-recovery GC and Corpus Drop idempotency.
//!
//!
//! Success criteria:
//!   1. Orphaned cur reclaim on mount: cur rows for the encode stream are reset
//!      to "new" (and subsequently drained) when the prior drainer's lease is stale.
//!   2. Live-drainer anti-yank (negative): a fresh lease blocks reclaim — the
//!      mounting corpus does NOT reset the live drainer's cur rows.
//!   3. Corpus Drop idempotency: drop_ingest_queue() is safe to call
//!      twice; the Drop impl calls it once and a manual call is harmless.
//!
//! Uses real on-disk SQLite (per-test temp dir) for DrainLease file interaction.
//! InMemoryStorage estates skip the DrainLease and crash recovery entirely (by
//! design — in-memory estates are single-process and cannot crash cross-process).

use corpus_kit::content_engine_queue::content_encode_stream_id;
use corpus_kit::{
    ContentIndexJob, Corpus, CorpusContentChange, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentSource, CorpusContentStore, CorpusDocumentStore, CorpusIndexUnitPolicy,
    CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use std::sync::Arc;
use std::{path::PathBuf, time::SystemTime};
use uuid::Uuid;

use crate::serial::shared_lock;

const NOW_MILLIS: i64 = 1_500_000_000_000;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// RAII temp-dir cleanup — removes the directory when dropped.
struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Create a per-test temp dir and return (storage, TempDir guard, sqlite_path).
/// The estate SQLite file is at `<tmpdir>/estate-<uuid>.sqlite3`.
/// The DrainLease file lands beside it as `encode.drain.lease`.
fn make_scratch_storage() -> (Arc<dyn Storage>, TempDir, String) {
    let dir = std::env::temp_dir().join(format!("corpuskit-reclaim-rust-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let sqlite_path = dir
        .join(format!("estate-{}.sqlite3", Uuid::new_v4()))
        .to_string_lossy()
        .into_owned();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: sqlite_path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
    (storage, TempDir(dir), sqlite_path)
}

/// Write a stale DrainLease file: owner = "dead-drainer", heartbeat = 20 s ago.
/// This simulates a crashed prior drainer whose lease is past the 15 s TTL.
fn write_stale_encode_lease(estate_dir: &PathBuf) {
    let stale_epoch = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
        - 20.0; // 20 s ago — past 15 s TTL
    let lease_path = estate_dir.join("encode.drain.lease");
    let text = format!("pid-99999-dead-drainer\n{}\n", stale_epoch);
    std::fs::write(&lease_path, text).expect("write stale lease");
}

/// Write a FRESH DrainLease file (heartbeat = now) to simulate a live drainer.
fn write_fresh_encode_lease(estate_dir: &PathBuf, owner: &str) {
    let now_epoch = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let lease_path = estate_dir.join("encode.drain.lease");
    let text = format!("{}\n{}\n", owner, now_epoch);
    std::fs::write(&lease_path, text).expect("write fresh lease");
}

/// Make an Arc<Corpus> backed by the given storage.
fn make_corpus(storage: Arc<dyn Storage>) -> Arc<Corpus> {
    Arc::new(
        Corpus::open(storage, EmbeddingModelConfig::Deterministic)
            .expect("Corpus::open must succeed"),
    )
}

mod reference_queue_restart;
mod reference_queue_counts;
mod reference_queue_governor;
mod orphaned_cur_reclaim;
mod live_drainer;
