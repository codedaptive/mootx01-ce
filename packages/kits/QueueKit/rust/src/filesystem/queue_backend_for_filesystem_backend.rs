// impl QueueBackend for FilesystemBackend: kept whole, one trait impl block, which Rust cannot split across files (S-535).

use std::any::Any;
use std::fs::{self, File};
use std::io::Write;

use crate::backend::{QueueBackend, WatchHandler};
use crate::error::QueueError;
use crate::identifier::{validate_identifier, validate_job_identifiers};
use crate::job::{
    encode_job, encode_signal, filename_for_job, hlc_key, ArtifactRef, Job, JobId,
    ObservationStatus, SessionId, SignalFile, StreamId, HLC,
};

use super::{
    create_exclusive, frontier_entries, list_jobs, newest_submitted_at, purgeable_done_jobs, remove_done_jobs, rename_no_replace,
    sync_purged_done, FilesystemBackend,
};

impl QueueBackend for FilesystemBackend {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn claim_pass(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        self.claim_if_open(stream, limit)
    }

    // SPEC B-1 durable write; steps 3–8 below number that sequence.
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        // Validate before any filesystem path construction (SPEC § 6).
        validate_job_identifiers(job)?;
        let encoded = encode_job(job);
        let filename = filename_for_job(job);
        let tmp_path = self.tmp_dir().join(&filename);
        let new_path = self.new_dir().join(&filename);

        // Step 3: O_CREAT | O_EXCL
        let mut f = create_exclusive(&tmp_path)
            .map_err(|e| QueueError::WriteFailed(format!("O_EXCL: {}", e)))?;
        // Steps 4 + 5 + 6
        f.write_all(&encoded).map_err(QueueError::from)?;
        f.sync_data().map_err(QueueError::from)?;
        drop(f);

        // Step 7: no-replace publish
        if let Err(e) = rename_no_replace(&tmp_path, &new_path) {
            // ENOENT — recreate and retry
            if let Some(2) = e.raw_os_error() { // ENOENT = 2 on Linux/macOS
                let _ = fs::create_dir_all(self.new_dir());
                if let Err(e2) = rename_no_replace(&tmp_path, &new_path) {
                    let _ = fs::remove_file(&tmp_path);
                    // EINVAL = 22 on macOS/Linux; ENOTSUP = 45 on macOS,
                    // 95 on Linux. ErrorKind::Unsupported does not cover macOS ENOTSUP.
                    if e2.kind() == std::io::ErrorKind::AlreadyExists
                        || e2.raw_os_error() == Some(22)
                        || (cfg!(target_os = "macos") && e2.raw_os_error() == Some(45))
                        || (cfg!(target_os = "linux") && e2.raw_os_error() == Some(95))
                    {
                        return Err(QueueError::RenameFailed {
                            from: tmp_path.display().to_string(),
                            to: new_path.display().to_string(),
                            msg: e2.to_string(),
                        });
                    }
                    return Err(QueueError::WriteFailed(
                        format!("rename retry: {}", e2)));
                }
            } else {
                let _ = fs::remove_file(&tmp_path);
                return Err(QueueError::RenameFailed {
                    from: tmp_path.display().to_string(),
                    to: new_path.display().to_string(),
                    msg: e.to_string(),
                });
            }
        }

        // Step 8: fsync the new/ directory
        if let Ok(d) = File::open(self.new_dir()) {
            let _ = d.sync_all();
        }
        Ok(())
    }

    // Batch enqueue: write all job files, then fsync new/ ONCE. The per-job
    // `write` fsyncs each file (sync_data) and the new/ directory; a bulk reindex
    // enqueuing tens of thousands of jobs serial-fsyncs a full core. Here each
    // file is still written O_EXCL + renamed into new/, but the durability
    // barrier is a single new/ fsync for the whole batch.
    //
    // Safe durability: a crash before the final fsync may lose some just-enqueued
    // jobs, but the bulk producer (reindex) derives its jobs from the durable
    // estate, so the next resume's reindex re-enqueues any drawer still missing
    // its index — AT-LEAST-ONCE via the estate as source of truth. Per-file
    // content is NOT fsynced before rename (matching the batched profile); a job
    // file that turns up empty after a crash fails to decode, so the drain
    // refuses it under B-6 and never hands it out, and reindex re-enqueues the
    // job. Streaming capture keeps per-job
    // durability via the unchanged `write`.
    fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
        if jobs.is_empty() {
            return Ok(0);
        }
        // Validate every job before the first file is created, so a refused
        // batch leaves nothing in the queue (SPEC § 6).
        for job in jobs {
            validate_job_identifiers(job)?;
        }
        let mut written = 0usize;
        for job in jobs {
            let encoded = encode_job(job);
            let filename = filename_for_job(job);
            let tmp_path = self.tmp_dir().join(&filename);
            let new_path = self.new_dir().join(&filename);
            let mut f = create_exclusive(&tmp_path)
                .map_err(|e| QueueError::WriteFailed(format!("O_EXCL: {}", e)))?;
            f.write_all(&encoded).map_err(QueueError::from)?;
            // No per-file sync_data — one new/ fsync below covers the batch.
            drop(f);
            if let Err(e) = rename_no_replace(&tmp_path, &new_path) {
                if let Some(2) = e.raw_os_error() {
                    let _ = fs::create_dir_all(self.new_dir());
                    if let Err(e2) = rename_no_replace(&tmp_path, &new_path) {
                        let _ = fs::remove_file(&tmp_path);
                        // EINVAL = 22 on macOS/Linux; ENOTSUP = 45 on macOS,
                        // 95 on Linux. Match errno, not ErrorKind::Unsupported.
                        if e2.kind() == std::io::ErrorKind::AlreadyExists
                            || e2.raw_os_error() == Some(22)
                            || (cfg!(target_os = "macos") && e2.raw_os_error() == Some(45))
                            || (cfg!(target_os = "linux") && e2.raw_os_error() == Some(95))
                        {
                            return Err(QueueError::RenameFailed {
                                from: tmp_path.display().to_string(),
                                to: new_path.display().to_string(),
                                msg: e2.to_string(),
                            });
                        }
                        return Err(QueueError::WriteFailed(format!("rename retry: {}", e2)));
                    }
                } else {
                    let _ = fs::remove_file(&tmp_path);
                    return Err(QueueError::RenameFailed {
                        from: tmp_path.display().to_string(),
                        to: new_path.display().to_string(),
                        msg: e.to_string(),
                    });
                }
            }
            written += 1;
        }
        // Single durability barrier for the whole batch.
        if let Ok(d) = File::open(self.new_dir()) {
            let _ = d.sync_all();
        }
        Ok(written)
    }

    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(self.claim_if_open(None, limit)?.unwrap_or_default())
    }

    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        // Validate before signal file path construction.
        validate_identifier(&job_id.0)?;
        if !status.is_terminal() {
            return Err(QueueError::InvalidTerminalStatus(
                status.raw().to_string()));
        }
        let name = self.find_claimed_file(job_id)?
            .ok_or_else(|| QueueError::JobNotFound(job_id.0.clone()))?;

        // Stamp before any write, so a refused stamp leaves nothing behind;
        // then write the signal file BEFORE renaming.
        let completed = self.next_hlc()?;
        let sig = SignalFile {
            job_id: job_id.clone(),
            status,
            artifacts,
            completed_at: completed,
        };
        let sig_data = encode_signal(&sig);
        let sig_tmp = self.tmp_dir().join(format!("{}.signal", job_id.0));
        let sig_final = self.done_dir().join(format!("{}.signal", job_id.0));
        let mut f = create_exclusive(&sig_tmp)
            .map_err(|e| QueueError::WriteFailed(e.to_string()))?;
        f.write_all(&sig_data).map_err(QueueError::from)?;
        f.sync_data().map_err(QueueError::from)?;
        drop(f);
        rename_no_replace(&sig_tmp, &sig_final).map_err(|e| {
            // Remove the unpublished temp signal so a retry can create it O_EXCL.
            let _ = fs::remove_file(&sig_tmp);
            QueueError::RenameFailed {
                from: sig_tmp.display().to_string(),
                to: sig_final.display().to_string(),
                msg: e.to_string(),
            }
        })?;

        rename_no_replace(&self.cur_dir().join(&name), &self.done_dir().join(&name))
            .map_err(|e| {
                // This call published the signal, but the job is still in cur/.
                // Roll it back so a refused job move leaves completion retryable.
                let _ = fs::remove_file(&sig_final);
                QueueError::RenameFailed {
                    from: name.clone(),
                    to: name,
                    msg: e.to_string(),
                }
            })?;
        Ok(())
    }

    // Batch completion: one cur/ scan builds a suffix → candidate index.
    // Index every suffix after '-' so dashed job ids remain addressable.
    // cur/ is shared across streams, whose ids may also contain '-': stream
    // x/job a-b and stream x-a/job b share the name ending "-x-a-b".
    // The suffix only narrows candidates; decode each and confirm its stored
    // id before writing a signal or moving it. Candidate queues follow ascending
    // byte-wise filename order, so the first confirmed match wins.
    //
    // Suffix indexing adds one entry and hashes its suffix per '-' in each name
    // (bounded by NAME_MAX); cur/ is still scanned once. Candidates are consumed
    // once and retired names are skipped across suffix keys, avoiding repeated
    // directory scans. Signals precede job-file renames; one done/ fsync at the
    // end replaces per-job fsyncs for the whole batch. An error return (a
    // refused stamp, a failed write or rename) stops at that job: earlier
    // completions stand, and the trailing done/ fsync is skipped. A refused
    // stamp (CounterExhausted) is taken before that job's signal is written,
    // so the job stays in cur/ with no signal. Reclaim redelivers jobs left in
    // cur/ after a crash. If their signal survived in done/, completion fails
    // with RenameFailed (EEXIST) until that signal is removed.
    fn complete_batch(
        &self,
        completions: &[(JobId, ObservationStatus)],
    ) -> Result<usize, QueueError> {
        if completions.is_empty() {
            return Ok(0);
        }
        // Validate all identifiers before touching the filesystem.
        for (job_id, _) in completions {
            validate_identifier(&job_id.0)?;
        }
        for (_, status) in completions {
            if !status.is_terminal() {
                return Err(QueueError::InvalidTerminalStatus(status.raw().to_string()));
            }
        }
        let mut entries = frontier_entries(&self.cur_dir(), "complete_batch")?;
        entries.sort();
        let mut by_id: std::collections::HashMap<&str, std::collections::VecDeque<usize>> =
            std::collections::HashMap::new();
        for (index, name) in entries.iter().enumerate() {
            for (offset, _) in name.match_indices('-') {
                by_id.entry(&name[offset + 1..]).or_default().push_back(index);
            }
        }

        let mut retired = std::collections::HashSet::new();
        let mut completed = 0usize;
        for (job_id, status) in completions {
            // No confirmed candidate is a no-op here, unlike single complete.
            let Some(candidates) = by_id.get_mut(job_id.0.as_str()) else { continue };
            let mut match_index = None;
            while let Some(index) = candidates.pop_front() {
                if retired.contains(&index) { continue; }
                let bytes = match fs::read(self.cur_dir().join(&entries[index])) {
                    Ok(bytes) => bytes,
                    Err(_) => continue,
                };
                let Ok(job) = crate::job::decode_job(&bytes) else { continue };
                if job.id == *job_id {
                    match_index = Some(index);
                    break;
                }
            }
            let Some(index) = match_index else { continue };
            let name = &entries[index];
            let completed_at = self.next_hlc()?;
            let sig = SignalFile {
                job_id: job_id.clone(),
                status: *status,
                artifacts: Vec::new(),
                completed_at,
            };
            let sig_data = encode_signal(&sig);
            let sig_tmp = self.tmp_dir().join(format!("{}.signal", job_id.0));
            let sig_final = self.done_dir().join(format!("{}.signal", job_id.0));
            // No per-file fsync — one done/ fsync below covers the whole batch.
            let mut f = create_exclusive(&sig_tmp)
                .map_err(|e| QueueError::WriteFailed(e.to_string()))?;
            f.write_all(&sig_data).map_err(QueueError::from)?;
            drop(f);
            rename_no_replace(&sig_tmp, &sig_final).map_err(|e| {
                // Remove the unpublished temp signal so a retry can create it O_EXCL.
                let _ = fs::remove_file(&sig_tmp);
                QueueError::RenameFailed {
                    from: sig_tmp.display().to_string(),
                    to: sig_final.display().to_string(),
                    msg: e.to_string(),
                }
            })?;
            rename_no_replace(&self.cur_dir().join(name), &self.done_dir().join(name)).map_err(|e| {
                // This call published the signal, but the job is still in cur/.
                // Roll it back so a refused job move leaves completion retryable.
                let _ = fs::remove_file(&sig_final);
                QueueError::RenameFailed {
                    from: name.clone(),
                    to: name.clone(),
                    msg: e.to_string(),
                }
            })?;
            retired.insert(index);
            completed += 1;
        }

        // Single durability barrier for the whole batch.
        if let Ok(d) = File::open(self.done_dir()) {
            let _ = d.sync_all();
        }
        Ok(completed)
    }

    fn release(&self, job_id: &JobId, _session: &SessionId) -> Result<(), QueueError> {
        self.release_claimed(job_id)
    }

    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        list_jobs(&self.cur_dir(), None)
    }

    // pending_count: the telemetry depth probe.
    //
    // Count files in `new/` and in `claim/`. A file in `new/` is a pending job
    // not yet claimed; a file in `claim/` is a job between the two renames of
    // `claim_entry` (SPEC I-3), whose claim is not yet published and which a
    // failed publish leaves for reclaim, so it is still pending. Counting it
    // keeps the transit visible: without it a job in `claim/` is in neither
    // frontier, and `await_drain` reads that momentary drop as progress.
    // `new/` is read before `claim/`, the order a job moves in, so a job
    // moving during the read is counted once or twice, never missed. A
    // non-existent directory counts zero; any other listing error is
    // `BackendUnavailable`.
    fn pending_count(&self) -> Result<usize, QueueError> {
        let mut count = 0usize;
        for dir in [self.new_dir(), self.claim_dir()] {
            count += frontier_entries(&dir, "pending_count")?.len();
        }
        Ok(count)
    }

    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(self.claim_if_open(Some(stream), limit)?.unwrap_or_default())
    }

    /// Count pending jobs in `new/` and `claim/` that belong to `stream`.
    ///
    /// Scans `new/` then `claim/` (a job between the two claim renames is
    /// still pending; see `pending_count`), decodes each file, counts those
    /// whose `stream_id` matches. Non-claiming: no file moves.
    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let mut count = 0usize;
        for dir in [self.new_dir(), self.claim_dir()] {
            count += frontier_entries(&dir, "pending_count_for_stream")?
                .iter()
                .filter_map(|name| fs::read(dir.join(name)).ok())
                .filter_map(|bytes| crate::job::decode_job(&bytes).ok())
                .filter(|job| &job.stream_id == stream)
                .count();
        }
        Ok(count)
    }

    fn newest_submitted_at(&self, stream: &StreamId) -> Result<Option<HLC>, QueueError> {
        newest_submitted_at(self, stream)
    }

    fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        list_jobs(&self.done_dir(), stream_id)
    }

    fn purge_completed(
        &self,
        stream: &StreamId,
        submitted_before_ms: i64,
        limit: usize,
    ) -> Result<usize, QueueError> {
        if limit == 0 {
            return Ok(0);
        }
        let done = self.done_dir();
        let mut candidates = purgeable_done_jobs(&done, stream, submitted_before_ms)?;
        candidates.sort_by(|(a, a_name), (b, b_name)| {
            hlc_key(&a.submitted_at).cmp(&hlc_key(&b.submitted_at)).then_with(|| a_name.cmp(b_name))
        });
        let mut removed = 0usize;
        let outcome = remove_done_jobs(&done, candidates.into_iter().take(limit), &mut removed);
        if removed > 0 {
            sync_purged_done(&done);
        }
        outcome.map(|()| removed)
    }

    // SPEC B-3: watch()
    //
    // Architecture: evented by default with automatic poll fallback.
    //
    //   Default build (`watch` feature, enabled by default):
    //     Attempts to set up `RecommendedWatcher` from the `notify` crate —
    //     inotify on Linux, kqueue/FSEvents on macOS, ReadDirectoryChangesW
    //     on Windows. If setup fails (inotify watch-limit exhausted,
    //     unsupported filesystem, etc.), falls back to `poll_watch_loop`
    //     automatically. Same drain-first contract on both paths.
    //
    //   No-watch build (--no-default-features --features filesystem):
    //     Uses `poll_watch_loop` directly. No external dependency.
    //     Useful for embedded targets or constrained environments.
    //
    // Both paths share the same wake contract: every wake calls drain_available()
    // as the authority on what is claimable — the wake is a hint, never
    // authoritative. Spurious wakes drain to empty harmlessly. A drain error
    // propagates fail-closed (SPEC §5 B-3).

    #[cfg(feature = "watch")]
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher};
        use std::sync::mpsc;

        let (tx, rx) = mpsc::channel();

        // Attempt evented watcher setup. Both `new` and `watch` can fail on
        // resource-exhausted or unsupported-fs conditions (inotify limits,
        // NFS, certain FUSE mounts). On any setup failure, fall back to
        // poll_watch_loop automatically; no error is surfaced for setup failures.
        let mut watcher = match RecommendedWatcher::new(tx, Config::default()) {
            Ok(w) => w,
            Err(_) => return self.poll_watch_loop(handler),
        };
        if watcher
            .watch(self.new_dir().as_path(), RecursiveMode::NonRecursive)
            .is_err()
        {
            return self.poll_watch_loop(handler);
        }

        // Drain anything already present before blocking on events. The watcher
        // is attached above, so a job written during this drain raises an event
        // the loop below sees (SPEC B-3, attach before the initial drain).
        self.drain_new_until_empty(&handler)?;

        loop {
            match rx.recv() {
                Ok(_event) => {
                    // Wake is a hint only; drain_available() is the authority
                    // on what is actually claimable (drain-first semantics).
                    self.drain_new_until_empty(&handler)?;
                }
                Err(e) => {
                    return Err(QueueError::WatcherFailed(e.to_string()));
                }
            }
        }
    }

    #[cfg(not(feature = "watch"))]
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        // No-watch build: poll_watch_loop is the sole implementation.
        self.poll_watch_loop(handler)
    }
}
