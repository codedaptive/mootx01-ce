//! Unit tests of the content engine queue, one file per behaviour; shared
//! fixtures and fakes live in the `*support` files.

/// The busy-store fixture and the busy error every busy test injects.
mod support;
/// Storage whose late-write transaction can be rolled back busy.
mod late_busy_support;
/// Storage and queue backend that hold a terminal completion before COMMIT.
mod terminal_commit_support;
/// Queue backend whose barrier poll runs a script, and its SQLite fixture.
mod scripted_poll_support;
mod owed_settle_support;
mod owed_settle_fakes;

/// Drain lease handoff: drop while a peer holds it, and reclaim on re-entry.
mod drain_lease;
/// Queue-job preparation: lane-one claims and counts folded once on retry.
mod queue_job_prepare;
/// A failing terminal completion surfaces and leaves the reference recoverable.
mod terminal_completion_error;
/// One keyword commit and one index-state read per drained batch.
mod keyword_commit;
/// The ingest queue depth answers from counts, never job rows.
mod ingest_queue_depth;
/// A busy store defers the job; real failures and refusals block it.
mod busy_store;
/// Busy passes advance no progress; the busy backoff schedule.
mod busy_progress;
/// The drain barrier settles progressing work and times out stalled work.
mod drain_await;
/// Late-busy transactions invalidate progress and cannot hold the barrier open.
mod late_busy;
/// The drain barrier waits for the terminal completion's commit.
mod await_drain_terminal_commit;
/// Each committed terminal completion re-arms the drain window.
mod terminal_commits_rearm;
/// The barrier measures new lows against a rebased committed depth.
mod committed_depth;
/// A busy claim invalidates progress made before it.
mod busy_claim;
mod drain_once_busy;
mod owed_settle_busy;
