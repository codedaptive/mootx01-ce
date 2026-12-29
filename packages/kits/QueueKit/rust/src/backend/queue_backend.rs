// QueueBackend: kept whole, one trait definition with its default method bodies, which Rust cannot split across files (S-535).

use std::any::Any;
use std::time::{Duration, Instant};

use crate::error::QueueError;
use crate::job::{ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId, HLC};

use super::WatchHandler;

pub trait QueueBackend: Send + Sync {
    fn write(&self, job: &Job) -> Result<(), QueueError>;

    /// Enqueue many jobs in one pass — the batch twin of `write`, for a bulk
    /// producer (e.g. the post-import reindex enqueuing tens of thousands of
    /// encode jobs). FilesystemBackend's per-job `write` fsyncs each file and the
    /// `new/` directory; over a bulk enqueue that serial-fsyncs a full core. The
    /// default loops `write` (correct for every backend); FilesystemBackend
    /// overrides it to write all files and fsync `new/` ONCE. This is a SEPARATE
    /// method, so the per-job `write` keeps its per-job durability for streaming
    /// capture — only the bulk caller, whose jobs are reconstructable from the
    /// estate (re-derived by reindex on the next resume), opts into the relaxed
    /// batched barrier.
    fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
        let mut written = 0usize;
        for job in jobs {
            self.write(job)?;
            written += 1;
        }
        Ok(written)
    }

    /// Claim at most `limit` pending jobs (all streams), oldest HLC first, under
    /// one fresh batch session, and return them. A caller that wants everything
    /// calls again until the result is empty; each call is its own transaction,
    /// so a process that stops between calls leaves the unclaimed remainder
    /// `new` and loses at most the one batch it was holding. `limit == 0`
    /// claims nothing.
    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError>;
    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError>;

    /// Complete many in-flight jobs in one pass — the batch twin of `complete`.
    ///
    /// Retires a whole drained batch without the per-job overhead `complete`
    /// pays: FilesystemBackend's per-job `complete` does a full `read_dir(cur/)`
    /// scan to locate each job's file (O(N²) over a batch) and an fsync per job.
    /// The default loops `complete` (correct for every backend, including
    /// PersistenceKit, which has no directory to scan); FilesystemBackend
    /// overrides it with one `cur/` scan and a single batched durability barrier.
    /// Completions carry no artifacts — a drain replies terminal with none.
    fn complete_batch(
        &self,
        completions: &[(JobId, ObservationStatus)],
    ) -> Result<usize, QueueError> {
        let mut completed = 0usize;
        for (job_id, status) in completions {
            self.complete(job_id, *status, Vec::new())?;
            completed += 1;
        }
        Ok(completed)
    }

    fn release(&self, _job_id: &JobId, _session: &SessionId) -> Result<(), QueueError> {
        Err(QueueError::BackendUnavailable(
            "release unsupported by the mounted backend".into(),
        ))
    }

    fn in_flight(&self) -> Result<Vec<Job>, QueueError>;

    /// Count in-flight jobs (status = "cur") across every stream, without
    /// reading or decoding any job row. The count twin of `in_flight()`.
    /// PersistenceKitBackend answers with one SQL aggregate; the default
    /// counts `in_flight()`.
    fn in_flight_count(&self) -> Result<usize, QueueError> {
        Ok(self.in_flight()?.len())
    }

    /// Count in-flight jobs (status = "cur") belonging to `stream` only,
    /// without reading or decoding any job row. The in-flight twin of
    /// `pending_count_for_stream`: PersistenceKitBackend answers with one SQL
    /// aggregate over `idx_queuekit_stream (stream_id, status)`; the default
    /// filters `in_flight()` by stream (exact — every job carries its
    /// `stream_id`).
    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        Ok(self
            .in_flight()?
            .iter()
            .filter(|j| &j.stream_id == stream)
            .count())
    }

    fn completed(&self, stream_id: Option<&StreamId>)
        -> Result<Vec<Job>, QueueError>;

    /// Remove up to `limit` done jobs of `stream` whose submit HLC physical
    /// time (ms) is before `submitted_before_ms`, oldest submit HLC first,
    /// and return the number removed (SPEC B-10).
    ///
    /// Bounds the done store, which otherwise grows without end. Never touches
    /// pending or in-flight jobs or other streams; `limit == 0` removes
    /// nothing; repeated calls can remove further qualifying jobs. The default
    /// returns `Ok(0)`: a backend with no done store of its own has nothing
    /// to remove.
    fn purge_completed(
        &self,
        _stream: &StreamId,
        _submitted_before_ms: i64,
        _limit: usize,
    ) -> Result<usize, QueueError> {
        Ok(0)
    }

    /// Count jobs in the pending frontier — not yet claimed: `new/` and
    /// `claim/` (a job between the two claim renames) on the Filesystem
    /// backend, status "new" on the PersistenceKit backend.
    ///
    /// A single depth read that claims nothing. Used by
    /// `await_drain` to detect an empty pending frontier, and available to
    /// telemetry as a depth probe.
    ///
    /// Required, no default: a backend that forgets the probe fails to COMPILE
    /// rather than at runtime.
    fn pending_count(&self) -> Result<usize, QueueError>;

    // ── Stream-scoped drain ──────────────────────

    /// Claim at most `limit` pending jobs that belong to `stream`, oldest HLC
    /// first. Bounded exactly like `drain_available`.
    ///
    /// Allows multiple consumers (encode, dreaming, signals) to share one
    /// per-estate queue without stealing each other's jobs. The
    /// `(stream_id, status)` index makes the predicated claim cheap on the PK
    /// backend; the Filesystem backend filters by decoding each `new/` file and
    /// matching `job.stream_id`.
    ///
    /// Required, no default: a stream-scoped drain cannot be built on the
    /// all-streams `drain_available`, which claims every stream's jobs and would
    /// leave the ones it does not return claimed. A backend that omits this
    /// method fails to COMPILE.
    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError>;

    /// Count pending jobs (status = "new") belonging to `stream` only.
    ///
    /// Safe for single-stream backends; PersistenceKitBackend and
    /// FilesystemBackend override with an exact per-stream count. The default
    /// delegates to `pending_count()` (conservative: may over-count in
    /// multi-stream queues).
    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let _ = stream;
        self.pending_count()
    }

    /// The greatest `submitted_at` among `stream`'s pending (`new/` and
    /// `claim/` on the Filesystem backend, status "new" on PersistenceKit) and
    /// in-flight jobs; `None` when the stream has none. A plain read: it moves, claims,
    /// locks and writes nothing, and reads neither done jobs nor other streams.
    ///
    /// The default is `BackendUnavailable` (SPEC §6, an operation the mounted
    /// backend does not support), not `Ok(None)`: through the trait alone the
    /// in-flight jobs can be listed (`in_flight()`) but the pending ones only
    /// counted, so no exact answer exists without claiming, and `None` would
    /// read as "the stream is empty".
    fn newest_submitted_at(&self, _stream: &StreamId) -> Result<Option<HLC>, QueueError> {
        Err(QueueError::BackendUnavailable(
            "newest_submitted_at unsupported by the mounted backend".into(),
        ))
    }

    /// Count every outstanding job (status "new" or "cur") across every
    /// stream, read as one count (the caveat below says what that means on
    /// each backend). The await-empty latch polls this, not
    /// `pending_count() + in_flight_count()`: a reclaim ("cur" → "new")
    /// landing between two separate reads makes both read zero and the latch
    /// return with the work still queued.
    ///
    /// Default: the pending read, THEN the in-flight read. In that order a
    /// job moving forward between the reads ("new" → "cur", or "cur" →
    /// "done") is counted at most twice, never missed. It is NOT a snapshot
    /// against a backward move ("cur" → "new"); a backend whose reclaim or
    /// release can run concurrently with a poll overrides this with a single
    /// read, as PersistenceKitBackend does. FilesystemBackend reclaims only at
    /// mount, before any poll.
    fn outstanding_count(&self) -> Result<usize, QueueError> {
        let pending = self.pending_count()?;
        Ok(pending + self.in_flight_count()?)
    }

    /// The outstanding jobs ("new" or "cur") belonging to `stream`, read as
    /// one count. Same default ordering and caveat as `outstanding_count`.
    fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let pending = self.pending_count_for_stream(stream)?;
        Ok(pending + self.in_flight_count_for_stream(stream)?)
    }

    /// Block until the queue has no pending and no in-flight work, then return.
    ///
    /// "Empty" means `outstanding_count() == 0` (one SQL read on PersistenceKit;
    /// the two-read default on Filesystem, see `outstanding_count` for the
    /// caveat): nothing
    /// waiting to be claimed (`new/`, or `claim/` mid-claim) and nothing
    /// claimed-but-not-yet-completed (`cur/`). A job is off both frontiers
    /// only once a consumer has drained it and called `complete(...)`, which
    /// moves it to `done/`. So this latch returns only after every enqueued job
    /// has been fully processed by a drain worker — the signal a bulk caller
    /// needs before it issues a recall.
    ///
    /// Returns PROMPTLY when the queue is already empty: the first poll reads
    /// zero and returns without sleeping. It does not hang on
    /// an empty queue.
    ///
    /// Polling, not a push latch: neither maildir nor the SQLite backend has a
    /// native completion event, so this polls `outstanding_count()` (pending
    /// plus in-flight; what one read means on each backend is in
    /// `outstanding_count`) on a fixed cadence. A drain worker running
    /// concurrently makes progress between polls; each poll re-reads the live
    /// count so that progress is observed on the next tick.
    ///
    /// `Instant`-based deadline (not an injected engine clock): this is a
    /// monotonic wait latch, NOT a deterministic engine. The determinism rule
    /// (pass `now` in) applies to computation engines, not to a real-time await
    /// primitive whose entire job is to wait on elapsed time.
    ///
    /// PROGRESS-BASED deadline, not a total monotonic-clock cap: the timeout resets
    /// every time the outstanding count (pending + in-flight) drops below its
    /// lowest observed value. A slow-but-progressing drain (e.g. CPU-bound
    /// encode workers under heavy core contention) therefore never
    /// false-times-out; a genuinely stuck worker (no frontier movement for
    /// `timeout`) still fails fast. Tracking the LOWEST observed outstanding —
    /// not the last — means concurrent enqueues (which raise the count) cannot
    /// extend the deadline; only real completions do.
    ///
    /// - Parameters:
    ///   - `poll_interval`: Sleep between frontier polls. Short enough that the
    ///     latch releases promptly after the last `complete`, long enough that
    ///     the poll loop does not spin a core.
    ///   - `timeout`: Upper bound on the wait WITHOUT observed progress. If the
    ///     outstanding count neither clears nor decreases for this long, returns
    ///     `QueueError::DrainTimeout` rather than blocking forever: a stuck drain
    ///     worker surfaces as an error, never a hang.
    /// - Returns: `Ok(())` once the outstanding count reads zero; `Err(DrainTimeout {..})`
    ///   on no-progress timeout; any backend error from the frontier probes.
    fn await_drain(
        &self,
        poll_interval: Duration,
        timeout: Duration,
    ) -> Result<(), QueueError> {
        // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
        let mut deadline = Instant::now() + timeout;
        let mut lowest_outstanding = usize::MAX;
        loop {
            // Re-read the outstanding count each iteration so concurrent
            // drain-worker progress (a job moving new/ → cur/ → done/) is
            // observed live. On PersistenceKit this is one SQL aggregate, so a
            // reclaim ("cur" → "new") cannot land between the reads. On
            // Filesystem the trait default reads pending then in-flight; a
            // backward move between those reads is the case that default does
            // not cover, and Filesystem avoids it by reclaiming only at mount
            // (see `outstanding_count`).
            let outstanding = self.outstanding_count()?;
            if outstanding == 0 {
                return Ok(());
            }
            if outstanding < lowest_outstanding {
                // Progress: a job left the frontiers since the last low-water
                // mark. Reset the no-progress deadline (see doc comment).
                lowest_outstanding = outstanding;
                // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
                deadline = Instant::now() + timeout;
            }
            // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
            if Instant::now() >= deadline {
                // The split is for the error only. The timeout decision above
                // was made on the outstanding count; these two reads run now,
                // pending first, and if either fails its error is returned
                // instead of DrainTimeout.
                return Err(QueueError::DrainTimeout {
                    pending: self.pending_count()?,
                    in_flight: self.in_flight_count()?,
                });
            }
            std::thread::sleep(poll_interval);
        }
    }

    /// Block until `stream` has no pending and no in-flight work.
    ///
    /// Stream-scoped twin of `await_drain`. On the
    /// shared per-estate `queue.sqlite` a single drainer (e.g. the encode pump)
    /// only processes its own stream; the global `await_drain` would wait on
    /// OTHER streams' jobs (e.g. `dreaming` enqueued on recall) that this
    /// drainer never claims, and return `DrainTimeout` once they stop moving.
    /// The barrier must therefore be stream-scoped, exactly as
    /// `drain_available_for_stream` scopes the claim. Default impl polls
    /// `outstanding_count_for_stream` (pending plus in-flight: one SQL read on
    /// PersistenceKit, the two-read default on Filesystem; see
    /// `outstanding_count` for the caveat). Both backends carry `stream_id` on
    /// every job so the count is exact.
    ///
    /// PROGRESS-BASED deadline, exactly as the global `await_drain`: `timeout`
    /// bounds the wait WITHOUT observed progress (the stream's outstanding
    /// count dropping below its lowest observed value), not the total wait —
    /// see the global default's doc comment for the rationale.
    fn await_drain_for_stream(
        &self,
        stream: &StreamId,
        poll_interval: Duration,
        timeout: Duration,
    ) -> Result<(), QueueError> {
        // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
        let mut deadline = Instant::now() + timeout;
        let mut lowest_outstanding = usize::MAX;
        loop {
            // Re-read each iteration; count only THIS stream (see `await_drain`
            // for what one read means on each backend).
            let outstanding = self.outstanding_count_for_stream(stream)?;
            if outstanding == 0 {
                return Ok(());
            }
            if outstanding < lowest_outstanding {
                // Progress: a job left this stream's frontiers. Reset the
                // no-progress deadline (see the global default's doc comment).
                lowest_outstanding = outstanding;
                // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
                deadline = Instant::now() + timeout;
            }
            // SPEC I-8: monotonic read, not a wall-clock read (claim-wait deadline).
            if Instant::now() >= deadline {
                // The split is for the error only: two fresh reads, pending
                // first, taken after the timeout decision (see `await_drain`).
                return Err(QueueError::DrainTimeout {
                    pending: self.pending_count_for_stream(stream)?,
                    in_flight: self.in_flight_count_for_stream(stream)?,
                });
            }
            std::thread::sleep(poll_interval);
        }
    }

    /// Watch for arriving jobs. Calls `handler` on each (Job, SessionId)
    /// pair as jobs become available. Blocks the calling thread until
    /// `handler` returns an error or until the watcher encounters a
    /// fatal error. Conforms to QUEUEKIT_SPEC B-3 watch semantics.
    ///
    /// Required, no default: an SDK backend that forgets `watch()` must fail to
    /// COMPILE rather than at runtime. Every conforming backend implements it.
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError>;

    #[doc(hidden)]
    fn claim_pass(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        match stream {
            Some(stream) => self.drain_available_for_stream(stream, limit),
            None => self.drain_available(limit),
        }
        .map(Some)
    }

    /// Downcast hook so a facade can specialise on a concrete backend (e.g.
    /// `PersistenceKitBackend`). Used by `QueueKit::reply_session` to take the
    /// PersistenceKit batch fast path when available, falling back to per-job
    /// completion otherwise.
    fn as_any(&self) -> &dyn Any;
}
