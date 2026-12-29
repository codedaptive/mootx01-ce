// impl QueueKit: kept whole, one inherent impl block (the facade methods and drain telemetry) over the facade's private state (S-535).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use intellectus_lib::{Intellectus, StatSample};

use crate::backend::QueueBackend;
use crate::error::QueueError;
use crate::job::{ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId};
#[cfg(feature = "persistencekit")]
use crate::persistencekit::PersistenceKitBackend;

use super::{QueueKit, QueueLatencyWindow, EMISSION_INTERVAL_S};

impl<B: QueueBackend> QueueKit<B> {
    /// Mount the given backend. Caller is responsible for directory setup
    /// (maildir dirs for FilesystemBackend) before constructing this facade.
    pub fn new(backend: B) -> Self {
        QueueKit {
            backend,
            latency_window: Mutex::new(QueueLatencyWindow::default()),
            estate_tag: Mutex::new("unknown".to_string()),
            last_emission_epoch: Mutex::new(0.0),
        }
    }

    /// Set the estate tag used in queue.* telemetry metrics. Should be set
    /// at mount time by the composition layer.
    pub fn set_estate_tag(&self, tag: &str) {
        if let Ok(mut t) = self.estate_tag.lock() {
            *t = tag.to_string();
        }
    }

    // MARK: - The four public methods (SPEC B-1 to B-4)

    /// Enqueue a job.
    pub fn send(&self, job: &Job) -> Result<(), QueueError> {
        self.backend.write(job)
    }

    /// Enqueue a batch of jobs in one pass — the bulk twin of `send`. Routes to
    /// the backend's `write_batch`, which for the filesystem backend writes all
    /// files and fsyncs `new/` ONCE instead of per job. Used by the bulk reindex.
    pub fn send_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
        self.backend.write_batch(jobs)
    }

    /// Claim at most `limit` available jobs (all streams) and emit telemetry.
    /// Callers that want the whole backlog repeat until the result is empty.
    pub fn drain(&self, limit: usize, now_epoch_secs: f64) -> Result<Vec<(Job, SessionId)>, QueueError> {
        let start = Instant::now();
        let Some(result) = self.backend.claim_pass(None, limit)? else {
            return Ok(Vec::new());
        };
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

        self.report_drain_stats(&result, elapsed_ms, now_epoch_secs);

        Ok(result)
    }

    /// Drain at most `limit` of the jobs belonging to `stream`.
    ///
    /// Routes to the backend's `drain_available_for_stream`, which on
    /// PersistenceKitBackend uses the `(stream_id, status)` index (one
    /// predicated bulk UPDATE) and on FilesystemBackend decodes-and-filters
    /// `new/`. Telemetry mirrors `drain()`: same estate tag, same latency window.
    pub fn drain_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
        now_epoch_secs: f64,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        let start = Instant::now();
        let Some(result) = self.backend.claim_pass(Some(stream), limit)? else {
            return Ok(Vec::new());
        };
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

        self.report_drain_stats(&result, elapsed_ms, now_epoch_secs);

        Ok(result)
    }

    /// Watch for arriving jobs. The closure is boxed here so the backend's
    /// `watch` stays non-generic (which keeps `QueueBackend` dyn-compatible).
    pub fn watch<F>(&self, handler: F) -> Result<(), QueueError>
    where
        F: Fn(Job, SessionId) -> Result<(), QueueError> + Send + Sync + 'static,
    {
        self.backend.watch(Box::new(handler))
    }

    /// Complete a job with a terminal status.
    pub fn reply(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        if !status.is_terminal() {
            return Err(QueueError::InvalidTerminalStatus(status.raw().to_string()));
        }
        self.backend.complete(job_id, status, artifacts)
    }

    /// Complete every in-flight job claimed under `session` in one pass — the
    /// batch twin of `reply`. Returns the number completed; returns 0 for a
    /// backend without the fast path, and the caller then falls back to per-job
    /// `reply`. The fast path is a downcast to `PersistenceKitBackend` via
    /// `as_any()`.
    #[must_use = "a return of 0 means the caller must fall back to per-job reply"]
    pub fn reply_session(
        &self,
        session: &SessionId,
        status: ObservationStatus,
    ) -> Result<usize, QueueError> {
        if !status.is_terminal() {
            return Err(QueueError::InvalidTerminalStatus(status.raw().to_string()));
        }
        // The PersistenceKit batch fast path is only present when that backend is
        // compiled in (feature-gated module). Without it, fall through to 0 so the
        // caller does per-job completion.
        #[cfg(feature = "persistencekit")]
        if let Some(pk) = self.backend.as_any().downcast_ref::<PersistenceKitBackend>() {
            return pk.complete_session(session, status);
        }
        let _ = session;
        Ok(0)
    }

    /// Complete a batch of jobs by id in one pass — the job-list twin of
    /// `reply_session`. Routes to the backend's `complete_batch`, which for the
    /// filesystem backend collapses the per-job `cur/` scan + per-job fsync into
    /// one scan and one durability barrier. Returns the number completed. Used by
    /// the corpus drain to retire a drained batch on backends (FilesystemBackend)
    /// that have no session fast path.
    pub fn reply_batch(
        &self,
        completions: &[(JobId, ObservationStatus)],
    ) -> Result<usize, QueueError> {
        self.backend.complete_batch(completions)
    }

    /// List in-flight jobs.
    pub fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.backend.in_flight()
    }

    /// The number of in-flight (claimed, not yet completed) jobs across every
    /// stream. Counts without reading job rows; prefer it to `in_flight().len()`.
    pub fn in_flight_count(&self) -> Result<usize, QueueError> {
        self.backend.in_flight_count()
    }

    /// The number of in-flight jobs belonging to `stream` only. Routes to the
    /// backend's aggregate count (PersistenceKitBackend: one indexed SQL
    /// `COUNT`), so a depth probe polled in a loop never decodes job rows.
    pub fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.backend.in_flight_count_for_stream(stream)
    }

    /// The number of jobs in the queue's pending frontier (`new/`, plus
    /// `claim/` mid-claim on the Filesystem backend) — submitted but not yet
    /// claimed. Public passthrough to the backend's `pending_count`,
    /// mirroring the public `in_flight()` probe so a status reader can observe
    /// queue depth without claiming or draining. `pending_count() +
    /// in_flight_count()` is the total outstanding work a drain has left;
    /// `outstanding_count()` reads that total in one read on PersistenceKit,
    /// and as the two-read trait default on Filesystem.
    pub fn pending_count(&self) -> Result<usize, QueueError> {
        self.backend.pending_count()
    }

    /// Count pending jobs belonging to `stream` only.
    ///
    /// Routes to the backend's `pending_count_for_stream`. Non-claiming.
    pub fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.backend.pending_count_for_stream(stream)
    }

    /// Every outstanding job ("new" or "cur") across every stream. The
    /// await-empty latch polls this. One read on PersistenceKit; the two-read
    /// trait default on Filesystem (see `QueueBackend::outstanding_count`).
    pub fn outstanding_count(&self) -> Result<usize, QueueError> {
        self.backend.outstanding_count()
    }

    /// The outstanding jobs of `stream`. One read on PersistenceKit; the
    /// two-read trait default on Filesystem (see `outstanding_count`).
    pub fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.backend.outstanding_count_for_stream(stream)
    }

    /// Reset every in-flight ("cur") job for `stream` back to "new",
    /// clearing the `session_id`. Returns the count of reclaimed rows.
    ///
    /// # Safety
    ///
    /// Must only be called immediately after the caller has successfully
    /// acquired the stream's `DrainLease` via `try_acquire`. Acquisition succeeds
    /// when the prior lease is absent, expired (heartbeat older than the 15 s
    /// TTL), held by an exited process, or already held by this drainer (the
    /// same owner token). Every "cur" row for this stream therefore belongs to a
    /// drainer that is gone or has stopped heartbeating, or to this drainer,
    /// whose own in-flight jobs go back to "new". The lease TTL keeps another live,
    /// heartbeating drainer from being reclaimed against.
    ///
    /// Routes to `PersistenceKitBackend::reclaim_in_flight_for_stream` when
    /// that backend is compiled in; returns `Ok(0)` for all other backends (the
    /// Filesystem backend has no shared inter-process "cur" state, and its own
    /// `reclaim_in_flight` runs at mount).
    pub fn reclaim_in_flight_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        #[cfg(feature = "persistencekit")]
        if let Some(pk) = self.backend.as_any().downcast_ref::<PersistenceKitBackend>() {
            return pk.reclaim_in_flight_for_stream(stream);
        }
        Ok(0)
    }

    /// Every pending ("new") and claimed ("cur") job of `stream`: the jobs that
    /// still owe work. Non-claiming. Only the `PersistenceKitBackend` (the
    /// shared per-estate queue.sqlite and the in-memory queue) carries this;
    /// other backends return an empty list.
    pub fn live_jobs(&self, stream: &StreamId) -> Result<Vec<Job>, QueueError> {
        #[cfg(feature = "persistencekit")]
        if let Some(pk) = self.backend.as_any().downcast_ref::<PersistenceKitBackend>() {
            return pk.live_jobs(stream);
        }
        let _ = stream;
        Ok(Vec::new())
    }

    /// Return the named claimed jobs to the pending frontier so a later drain
    /// claims them again — the drainer's "not now" reply for work that could
    /// not be attempted for a transient reason. Only jobs still in flight are
    /// moved; completed jobs are untouched. Returns the number moved.
    ///
    /// Only the `PersistenceKitBackend` carries this (the shared per-estate
    /// queue.sqlite and the in-memory queue); other backends return `Ok(0)`.
    pub fn release_jobs(&self, ids: &[JobId]) -> Result<usize, QueueError> {
        #[cfg(feature = "persistencekit")]
        if let Some(pk) = self.backend.as_any().downcast_ref::<PersistenceKitBackend>() {
            return pk.release_jobs(ids);
        }
        let _ = ids;
        Ok(0)
    }

    /// List completed jobs, optionally filtered by stream.
    pub fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.backend.completed(stream_id)
    }

    /// Remove up to `limit` done jobs of `stream` submitted before
    /// `submitted_before_ms` (submit HLC physical time, ms), oldest first,
    /// returning the number removed. Bounds the done store's growth; pending
    /// and in-flight jobs are never touched (SPEC B-10).
    pub fn purge_completed(
        &self,
        stream: &StreamId,
        submitted_before_ms: i64,
        limit: usize,
    ) -> Result<usize, QueueError> {
        self.backend.purge_completed(stream, submitted_before_ms, limit)
    }

    /// Block until the queue has no pending and no in-flight work.
    pub fn await_drain(
        &self,
        poll_interval: Duration,
        timeout: Duration,
    ) -> Result<(), QueueError> {
        self.backend.await_drain(poll_interval, timeout)
    }

    /// Block until `stream` has no pending and no in-flight work. Stream-scoped
    /// twin of `await_drain`: a per-stream drainer on the shared per-estate queue
    /// must not wait on other streams' jobs it never processes.
    pub fn await_drain_for_stream(
        &self,
        stream: &StreamId,
        poll_interval: Duration,
        timeout: Duration,
    ) -> Result<(), QueueError> {
        self.backend.await_drain_for_stream(stream, poll_interval, timeout)
    }

    /// Access the underlying backend directly (for tests or advanced use).
    pub fn backend(&self) -> &B {
        &self.backend
    }

    // MARK: - Telemetry

    pub(super) fn report_drain_stats(
        &self,
        drained: &[(Job, SessionId)],
        drain_latency_ms: f64,
        now: f64,
    ) {
        // Off-path gate: single atomic bool check. ~1 ns when disabled.
        if !Intellectus::is_enabled() {
            return;
        }

        // Sample the latency window on every drain tick (window accumulates
        // between emissions). Check the throttle gate while holding the epoch lock.
        let (p50, p95, should_emit) = {
            let Ok(mut window) = self.latency_window.lock() else { return };
            window.append(drain_latency_ms);
            let p50 = window.percentile(50.0);
            let p95 = window.percentile(95.0);
            let Ok(mut last_epoch) = self.last_emission_epoch.lock() else { return };
            let should_emit = now - *last_epoch >= EMISSION_INTERVAL_S;
            if should_emit { *last_epoch = now; }
            (p50, p95, should_emit)
        };

        // Rate-limit: skip all emission until the interval elapses.
        if !should_emit {
            return;
        }

        // All Intellectus::report_sample calls below fire at most once per EMISSION_INTERVAL_S.
        let estate_tag = self.estate_tag.lock()
            .map(|t| t.clone())
            .unwrap_or_else(|_| "unknown".to_string());

        let tags: HashMap<String, String> = [
            ("estate".to_string(), estate_tag),
            ("kit".to_string(), "QueueKit".to_string()),
        ]
        .into_iter()
        .collect();

        // Depth probe — if it fails, emit gap sentinel instead of fabricated zero.
        // A fabricated zero is indistinguishable from a genuinely empty queue.
        match self.backend.pending_count() {
            Ok(depth) => {
                Intellectus::report_sample(StatSample::metric(
                    "queue.depth".into(),
                    depth as f64,
                    tags.clone(),
                    now,
                ));

                // idle_nonempty: only honest when depth is known.
                let idle = if depth > 0 && drained.is_empty() {
                    1.0
                } else {
                    0.0
                };
                Intellectus::report_sample(StatSample::metric(
                    "queue.idle_nonempty".into(),
                    idle,
                    tags.clone(),
                    now,
                ));

                // Head-of-line age when idle+nonempty.
                if depth > 0 && drained.is_empty() {
                    Intellectus::report_sample(StatSample::metric(
                        "queue.head_of_line_age_s".into(),
                        0.0,
                        tags.clone(),
                        now,
                    ));
                }
            }
            Err(_) => {
                Intellectus::report_sample(StatSample::metric(
                    "queue.depth_unavailable".into(),
                    1.0,
                    tags.clone(),
                    now,
                ));
            }
        }

        // Drain count (reflects this drain call, at emission time).
        Intellectus::report_sample(StatSample::metric(
            "queue.drain_count".into(),
            drained.len() as f64,
            tags.clone(),
            now,
        ));

        // Latency percentiles from the rolling window — already computed above.
        // Both values reflect ALL drain ticks since the last emission.
        Intellectus::report_sample(StatSample::metric(
            "queue.latency_p50_ms".into(),
            p50,
            tags.clone(),
            now,
        ));
        Intellectus::report_sample(StatSample::metric(
            "queue.latency_p95_ms".into(),
            p95,
            tags.clone(),
            now,
        ));

        // Head-of-line age from drained jobs (proxy for pipeline latency).
        // HLC physical_time is milliseconds since epoch.
        if !drained.is_empty() {
            if let Some(oldest) = drained.iter().min_by_key(|(j, _)| j.submitted_at.physical_time) {
                let submit_epoch_s = oldest.0.submitted_at.physical_time as f64 / 1000.0;
                let age_s = (now - submit_epoch_s).max(0.0);
                Intellectus::report_sample(StatSample::metric(
                    "queue.head_of_line_age_s".into(),
                    age_s,
                    tags,
                    now,
                ));
            }
        }
    }
}
