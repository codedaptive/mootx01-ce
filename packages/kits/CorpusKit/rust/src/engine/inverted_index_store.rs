mod aside_build_outcome;
mod aside_log;
mod build_aside;
mod catch_up_and_publish;
mod read_point;
mod rebuild_scheduler;
mod run_rebuild_duty;
#[cfg(any(test, feature = "test-seams"))]
mod test_seams;
mod replay_remainder;
mod write_sessions;
mod bulk_maintenance;
mod corpus_counts;
mod counts_delta;
mod drop_release;
#[cfg(any(test, feature = "test-seams"))]
mod open_with_resident_memory_ledger;
mod residency;
mod sqlite_scorer;
mod document_writes;
mod index_load;
mod index_query;
mod indexed_item_ids;
mod ingest_postings_shard;
mod lock_resident;
mod shared_for;
mod store_open;
mod write_session;
mod begin_writes;
mod commit_writes;
mod cold_build;
mod abandon_writes;
#[cfg(any(test, feature = "test-seams"))]
mod inspect_resident;

use crate::BM25ResidentIndex;
use persistence_kit::Storage;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Condvar, Mutex};
use aside_log::AsideLog;
use write_sessions::WriteSessions;

#[cfg(any(test, feature = "test-seams"))]
pub use aside_build_outcome::AsideBuildOutcome;
#[cfg(not(any(test, feature = "test-seams")))]
pub(crate) use aside_build_outcome::AsideBuildOutcome;

pub use ingest_postings_shard::IngestPostingsShard;

pub struct InvertedIndexStore {
    storage: Arc<dyn Storage>,
    ledger: &'static persistence_kit::ResidentMemoryLedger,
    ledger_owner: String,
    counts: Mutex<Option<super::KeywordCorpusCounts>>,
    refused: AtomicBool,
    refused_token: AtomicU64,
    cold_build_lock: Mutex<()>,
    cold_build_done: AtomicBool,
    drop_pending: AtomicBool,
    schedulers: Mutex<Vec<std::sync::Weak<dyn super::BM25RebuildScheduling>>>,
    resident: Mutex<Option<BM25ResidentIndex>>,
    sessions: Mutex<WriteSessions>,
    sessions_changed: Condvar,
    aside_log: Mutex<Option<AsideLog>>,
    #[cfg(feature = "test-seams")]
    aside_build_hold: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    next_token: AtomicU64,
    durable_commits: AtomicU64,
}
