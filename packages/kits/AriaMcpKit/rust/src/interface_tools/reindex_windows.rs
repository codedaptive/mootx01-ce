//! The two no-progress windows of the reindex drawer pass's waits. They share
//! one file because both bound how long `run_reindex_missing_drawers` waits on
//! the encode queue.

/// How long `run_reindex_missing_drawers` waits on an encode queue whose
/// outstanding count has not fallen before it stops waiting and moves on. The
/// wait only observes the lease-holding drain worker; when no process is
/// draining (a killed claimant's jobs sit in flight until a drainer takes the
/// lease) the count never moves and an unbounded wait would hang the sweep. Ten
/// minutes is far longer than one drain batch takes, so a live drain that is
/// merely slow does not trip it; the jobs stay queued and the drain finishes
/// them when a drainer runs.
pub(super) const REINDEX_STALL_WINDOW: std::time::Duration = std::time::Duration::from_secs(600);

/// The no-progress window of each small-delta drain-barrier wait: the 30 s
/// `CorpusContentEngine::await_ingest_drain` uses, so one wait stalls after the same 30 s.
pub(super) const SMALL_DELTA_DRAIN_WINDOW: std::time::Duration = std::time::Duration::from_secs(30);
