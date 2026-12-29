// FilesystemBackend (Rust) per QUEUEKIT_SPEC I-2, I-3, B-1 to B-7 and C-7.
// Kept over 150 lines only for its inline test modules, which reach the
// module's private items through `super::*`; its items are in `src/filesystem/`.

#[cfg(test)]
use std::fs;
#[cfg(all(test, unix))]
use std::fs::File;
#[cfg(all(test, unix))]
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
use crate::backend::QueueBackend;
#[cfg(all(test, unix))]
use crate::error::QueueError;
#[cfg(all(test, unix))]
use crate::job::filename_for_job;

mod stale_tmp;
mod claim_prefix_len;
mod watch_poll_interval;
mod filesystem_backend;
mod create_exclusive;
mod rename_no_replace;
mod retire_refused_file;
mod filesystem_backend_impl;
mod with_hlc_generator;
mod queue_backend_for_filesystem_backend;
mod frontier_entries;
mod list_jobs;
mod remove_done_jobs;
mod sync_purged_done;
mod purgeable_done_jobs;
mod newest_submitted_at;
mod with_claim_gate;
mod claim_if_open;
mod claim_all_from_new;
mod claim_stream_from_new;
mod find_claimed_file;
mod release_claimed;

pub use filesystem_backend::FilesystemBackend;
use claim_prefix_len::CLAIM_PREFIX_LEN;
use create_exclusive::create_exclusive;
use frontier_entries::frontier_entries;
use list_jobs::list_jobs;
use newest_submitted_at::newest_submitted_at;
use purgeable_done_jobs::purgeable_done_jobs;
use remove_done_jobs::remove_done_jobs;
use rename_no_replace::rename_no_replace;
use retire_refused_file::retire_refused_file;
use stale_tmp::STALE_TMP;
use sync_purged_done::sync_purged_done;
use watch_poll_interval::WATCH_POLL_INTERVAL;

/// A thread-local hook for source disappearance immediately before a B-6
/// move. The hook and its call site are absent from non-test builds.
#[cfg(test)]
mod refused_move_hook;

/// A thread-local hook that receives each path immediately before the purge
/// unlinks it: the job file, then, when the job file was removed, its signal.
/// The hook and its call sites are absent from non-test builds.
#[cfg(test)]
mod purge_unlink_hook;

/// A thread-local hook that replaces the purge's done/ sync: `sync_purged_done`
/// hands it done/'s path and the opened directory instead of calling
/// `sync_all`, so the hook must call `sync_all` itself. The purge syncs only
/// when at least one job file was unlinked, also when a later remove fails.
/// The hook and its call site are absent from non-test builds.
#[cfg(test)]
mod purge_sync_hook;

/// QUEUEKIT_SPEC B-6 (R-68): both Filesystem drains log a refused file's
/// retirement or failed move, never its content. ENOENT is silent only when
/// the source is gone (another drainer retired it).
#[cfg(test)]
mod refused_log_tests {
    use super::*;
    use crate::job::{HLC, Job, JobId, StreamId};
    use crate::refused_log::tap::capture;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn job(id: &str, phys: i64) -> Job {
        Job {
            id: JobId(id.to_string()),
            stream_id: StreamId("s".to_string()),
            submitted_at: HLC { physical_time: phys, logical_count: 0, node_id: 1 },
            priority: 50,
            payload: b"ok".to_vec(),
            extensions: serde_json::Map::new(),
        }
    }

    /// A backend over a fresh root holding a good job and a refused one whose
    /// content carries a marker, the good job sorting first; returns the
    /// refused file's name.
    fn seed() -> (PathBuf, FilesystemBackend, String) {
        seed_at(1, 2)
    }

    /// `seed` with the physical times chosen. File names start with the HLC,
    /// so these set which file the drain reaches first.
    fn seed_at(good_phys: i64, poison_phys: i64) -> (PathBuf, FilesystemBackend, String) {
        let root = std::env::temp_dir()
            .join(format!("queuekit-refusal-log-{}", uuid::Uuid::new_v4()));
        let backend = FilesystemBackend::new(&root, 1).unwrap();
        backend.write(&job("good", good_phys)).unwrap();
        backend.write(&job("bad", poison_phys)).unwrap();
        let name = fs::read_dir(root.join("new")).unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .find(|n| n.contains("bad")).unwrap();
        fs::write(root.join("new").join(&name), br#"{"secret-content-marker":"#).unwrap();
        (root, backend, name)
    }

    fn expect_one_line(lines: &[String], name: &str) {
        assert_eq!(lines, [format!("[QueueKit] retired refused job file to done/: {name}")]);
        assert!(!lines.concat().contains("secret"));
    }

    #[test]
    fn all_streams_drain_logs_one_line_naming_the_retired_file() {
        let (root, backend, name) = seed();
        let (drained, lines) = capture(|| backend.drain_available(100_000).unwrap());
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        expect_one_line(&lines, &name);
        let (again, lines) = capture(|| backend.drain_available(100_000).unwrap());
        assert!(again.is_empty());
        assert!(lines.is_empty(), "a retired file is not refused again");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stream_drain_logs_one_line_naming_the_retired_file() {
        let (root, backend, name) = seed();
        let s = StreamId("s".to_string());
        let (drained, lines) = capture(|| backend.drain_available_for_stream(&s, 100_000).unwrap());
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        expect_one_line(&lines, &name);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn all_streams_drain_logs_one_line_for_refused_file_collision() {
        // The poison sorts first, so returning the good job proves the drain
        // continues past the collision.
        let (root, backend, name) = seed_at(2, 1);
        let poison = fs::read(root.join("new").join(&name)).unwrap();
        let occupant = b"distinct done occupant";
        fs::write(root.join("done").join(&name), occupant).unwrap();

        let (result, lines) = capture(|| backend.drain_available(100_000));
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert_eq!(fs::read(root.join("cur").join(&name)).unwrap(), poison);
        assert!(!root.join("new").join(&name).exists());
        assert_eq!(fs::read(root.join("done").join(&name)).unwrap(), occupant);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(lines, [format!(
            "[QueueKit] refused job file not retired: done/ already holds {name}"
        )]);
    }

    #[cfg(unix)]
    #[test]
    fn all_streams_drain_logs_one_line_when_refused_file_move_fails() {
        // Poison sorts first; a good job returned proves the failed move
        // does not abort the drain. Probe permissions because root bypasses them.
        let (root, backend, name) = seed_at(2, 1);
        let poison = fs::read(root.join("new").join(&name)).unwrap();
        let done = root.join("done");
        fs::set_permissions(&done, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::write(done.join("probe"), b"probe").is_ok() {
            fs::set_permissions(&done, fs::Permissions::from_mode(0o755)).unwrap();
            fs::remove_dir_all(&root).unwrap();
            return;
        }

        let (result, lines) = capture(|| backend.drain_available(100_000));
        fs::set_permissions(&done, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert_eq!(fs::read(root.join("cur").join(&name)).unwrap(), poison);
        assert!(!root.join("new").join(&name).exists());
        assert!(!done.join(&name).exists());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(lines, [format!(
            "[QueueKit] refused job file not retired: move to done/ failed (errno 13) for {name}"
        )]);
    }

    #[cfg(unix)]
    #[test]
    fn stream_drain_logs_one_line_when_refused_file_move_fails() {
        // Poison sorts first; a good job returned proves the failed move
        // does not abort the drain. Probe permissions because root bypasses them.
        let (root, backend, name) = seed_at(2, 1);
        let poison = fs::read(root.join("new").join(&name)).unwrap();
        let done = root.join("done");
        fs::set_permissions(&done, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::write(done.join("probe"), b"probe").is_ok() {
            fs::set_permissions(&done, fs::Permissions::from_mode(0o755)).unwrap();
            fs::remove_dir_all(&root).unwrap();
            return;
        }
        let s = StreamId("s".to_string());

        let (result, lines) = capture(|| backend.drain_available_for_stream(&s, 100_000));
        fs::set_permissions(&done, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert_eq!(fs::read(root.join("new").join(&name)).unwrap(), poison);
        assert!(!root.join("cur").join(&name).exists());
        assert!(!done.join(&name).exists());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(lines, [format!(
            "[QueueKit] refused job file not retired: move to done/ failed (errno 13) for {name}"
        )]);
    }

    #[test]
    fn all_streams_drain_logs_one_line_when_done_directory_is_missing() {
        // Poison sorts first, so the good job proves an ENOENT with the source
        // present does not abort the drain.
        let (root, backend, name) = seed_at(2, 1);
        let poison = fs::read(root.join("new").join(&name)).unwrap();
        fs::remove_dir(root.join("done")).unwrap();

        let (result, lines) = capture(|| backend.drain_available(100_000));
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert_eq!(fs::read(root.join("cur").join(&name)).unwrap(), poison);
        assert!(!root.join("new").join(&name).exists());
        assert!(!root.join("done").exists());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(lines, [format!(
            "[QueueKit] refused job file not retired: move to done/ failed (errno 2) for {name}"
        )]);
    }

    #[test]
    fn stream_drain_logs_one_line_when_done_directory_is_missing() {
        // Poison sorts first, so the good job proves an ENOENT with the source
        // present does not abort the drain.
        let (root, backend, name) = seed_at(2, 1);
        let poison = fs::read(root.join("new").join(&name)).unwrap();
        fs::remove_dir(root.join("done")).unwrap();
        let s = StreamId("s".to_string());

        let (result, lines) = capture(|| backend.drain_available_for_stream(&s, 100_000));
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert_eq!(fs::read(root.join("new").join(&name)).unwrap(), poison);
        assert!(!root.join("cur").join(&name).exists());
        assert!(!root.join("done").exists());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(lines, [format!(
            "[QueueKit] refused job file not retired: move to done/ failed (errno 2) for {name}"
        )]);
    }

    #[test]
    fn all_streams_drain_is_silent_when_refused_file_move_finds_no_entry() {
        let (root, backend, name) = seed_at(2, 1);
        let expected_source = root.join("cur").join(&name);

        // Simulate another drainer retiring the source after decoding, with
        // done/ still present so the move's real ENOENT is source-gone only.
        let (result, lines) = refused_move_hook::with_hook(
            move |source| {
                assert_eq!(source, expected_source.as_path());
                fs::remove_file(source).unwrap();
            },
            || capture(|| backend.drain_available(100_000)),
        );
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert!(!root.join("cur").join(&name).exists());
        assert!(!root.join("new").join(&name).exists());
        assert!(root.join("done").is_dir());
        assert!(!root.join("done").join(&name).exists());
        fs::remove_dir_all(&root).unwrap();
        assert!(lines.is_empty(), "{lines:?}");
    }

    #[test]
    fn stream_drain_is_silent_when_refused_file_move_finds_no_entry() {
        let (root, backend, name) = seed_at(2, 1);
        let expected_source = root.join("new").join(&name);
        let s = StreamId("s".to_string());

        // Simulate another drainer retiring the source after decoding, with
        // done/ still present so the move's real ENOENT is source-gone only.
        let (result, lines) = refused_move_hook::with_hook(
            move |source| {
                assert_eq!(source, expected_source.as_path());
                fs::remove_file(source).unwrap();
            },
            || capture(|| backend.drain_available_for_stream(&s, 100_000)),
        );
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert!(!root.join("new").join(&name).exists());
        assert!(!root.join("cur").join(&name).exists());
        assert!(root.join("done").is_dir());
        assert!(!root.join("done").join(&name).exists());
        fs::remove_dir_all(&root).unwrap();
        assert!(lines.is_empty(), "{lines:?}");
    }

    #[test]
    fn stream_drain_logs_one_line_for_refused_file_collision() {
        // The poison sorts first, so returning the good job proves the drain
        // continues past the collision.
        let (root, backend, name) = seed_at(2, 1);
        let poison = fs::read(root.join("new").join(&name)).unwrap();
        let occupant = b"distinct done occupant";
        fs::write(root.join("done").join(&name), occupant).unwrap();
        let s = StreamId("s".to_string());

        let (result, lines) = capture(|| backend.drain_available_for_stream(&s, 100_000));
        assert!(result.is_ok(), "{result:?}");
        let drained = result.unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.0.as_str()).collect::<Vec<_>>(), ["good"]);
        assert_eq!(fs::read(root.join("new").join(&name)).unwrap(), poison);
        assert!(!root.join("cur").join(&name).exists());
        assert_eq!(fs::read(root.join("done").join(&name)).unwrap(), occupant);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(lines, [format!(
            "[QueueKit] refused job file not retired: done/ already holds {name}"
        )]);
    }
}

/// QUEUEKIT_SPEC B-10 (R-321, S-301): the Filesystem purge's unlink paths. The
/// hook runs on a job file's path immediately before the purge unlinks it.
// Unix only: the unlink failures are made with directory permission bits.
#[cfg(all(test, unix))]
mod purge_unlink_tests {
    use super::*;
    use crate::job::{HLC, Job, JobId, ObservationStatus, StreamId};
    use std::cell::RefCell;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::rc::Rc;

    const P: i64 = 1_700_000_000_000;

    fn job(id: &str, offset: i64) -> Job {
        Job {
            id: JobId(id.to_string()),
            stream_id: StreamId("s".to_string()),
            submitted_at: HLC { physical_time: P + offset, logical_count: 0, node_id: 1 },
            priority: 50,
            payload: b"ok".to_vec(),
            extensions: serde_json::Map::new(),
        }
    }

    /// Whether a read-only directory refuses an unlink for this process. Root
    /// ignores directory modes, so the chmod tests would inject no fault and
    /// are skipped. Probed with a write, as tests/watch_drain_errors.rs does:
    /// `libc` is not a dependency, so there is no euid check.
    fn permissions_refuse() -> bool {
        let dir = std::env::temp_dir().join(format!("queuekit-purge-probe-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        let refused = File::create(dir.join("probe")).is_err();
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&dir);
        refused
    }

    /// A root removed on drop (done/ set back to 0o755 first), holding the
    /// done jobs a (P+1) and, when asked, b (P+2) on "s".
    struct Root {
        path: PathBuf,
        backend: FilesystemBackend,
        a: Job,
        b: Job,
    }

    impl Root {
        fn with_a_and_b() -> Self {
            Self::with_done(&["a", "b"])
        }

        fn with_a_only() -> Self {
            Self::with_done(&["a"])
        }

        fn with_done(ids: &[&str]) -> Self {
            let path = std::env::temp_dir().join(format!("queuekit-purge-unlink-{}", uuid::Uuid::new_v4()));
            let backend = FilesystemBackend::new(&path, 1).unwrap();
            let (a, b) = (job("a", 1), job("b", 2));
            let done: Vec<&Job> = [&a, &b].into_iter().filter(|j| ids.contains(&j.id.0.as_str())).collect();
            for j in &done {
                backend.write(j).unwrap();
            }
            assert_eq!(backend.drain_available_for_stream(&a.stream_id, 10).unwrap().len(), done.len());
            for j in &done {
                backend.complete(&j.id, ObservationStatus::Done, Vec::new()).unwrap();
            }
            Root { path, backend, a, b }
        }

        fn done(&self) -> PathBuf {
            self.path.join("done")
        }

        fn job_file(&self, j: &Job) -> PathBuf {
            self.done().join(filename_for_job(j))
        }

        fn signal(&self, j: &Job) -> PathBuf {
            self.done().join(format!("{}.signal", j.id.0))
        }

        fn set_done_mode(&self, mode: u32) {
            fs::set_permissions(self.done(), fs::Permissions::from_mode(mode)).unwrap();
        }

        fn completed_ids(&self) -> Vec<String> {
            self.backend.completed(Some(&self.a.stream_id)).unwrap().into_iter().map(|j| j.id.0).collect()
        }

        /// Purge "s" at cutoff P+5, limit 10, with `on_unlink` run before each
        /// unlink. The sync hook stands in for the purge's done/ sync: it
        /// records the path and the opened directory's inode, then runs the
        /// real `sync_all`. Returns the result and every recorded sync.
        fn purge(&self, on_unlink: impl Fn(&Path) + 'static) -> (Result<usize, QueueError>, Vec<(PathBuf, u64)>) {
            let syncs = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&syncs);
            let result = purge_unlink_hook::with_hook(on_unlink, || {
                purge_sync_hook::with_hook(
                    move |path: &Path, file: &File| {
                        record.borrow_mut().push((path.to_path_buf(), file.metadata().unwrap().ino()));
                        file.sync_all().unwrap();
                    },
                    || self.backend.purge_completed(&self.a.stream_id, P + 5, 10),
                )
            });
            let synced = syncs.borrow().clone();
            (result, synced)
        }

        /// Exactly one sync ran, on done/'s path and on done/ itself (its inode).
        fn assert_one_done_sync(&self, syncs: &[(PathBuf, u64)]) {
            let done_inode = fs::metadata(self.done()).unwrap().ino();
            assert_eq!(syncs, [(self.done(), done_inode)]);
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::set_permissions(self.done(), fs::Permissions::from_mode(0o755));
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn chmod_on(target: PathBuf, done: PathBuf, mode: u32) -> impl Fn(&Path) + 'static {
        move |path| {
            if path == target.as_path() {
                fs::set_permissions(&done, fs::Permissions::from_mode(mode)).unwrap();
            }
        }
    }

    fn assert_write_failed_with_os_error(result: &Result<usize, QueueError>) {
        match result {
            Err(QueueError::WriteFailed(msg)) => assert!(msg.contains("os error 13"), "{msg}"),
            other => panic!("expected WriteFailed carrying the OS error, got {other:?}"),
        }
    }

    /// Removing jobs syncs done/ exactly once (SPEC B-10).
    #[test]
    fn filesystem_purge_syncs_done_once_when_it_removes_jobs() {
        let root = Root::with_a_and_b();
        let (result, syncs) = root.purge(|_| {});
        assert_eq!(result.unwrap(), 2);
        root.assert_one_done_sync(&syncs);
    }

    /// A job file another purger removed between listing and unlink is not
    /// counted; the purge goes on to the next job.
    #[test]
    fn filesystem_purge_does_not_count_a_job_file_a_concurrent_purger_removed() {
        let root = Root::with_a_and_b();
        let (a_file, a_signal) = (root.job_file(&root.a), root.signal(&root.a));
        let (result, _) = root.purge(move |path| {
            if path == a_file.as_path() {
                fs::remove_file(&a_file).unwrap();
                fs::remove_file(&a_signal).unwrap();
            }
        });
        assert_eq!(result.unwrap(), 1);
        assert!(root.completed_ids().is_empty());
        for j in [&root.a, &root.b] {
            assert!(!root.job_file(j).exists(), "job file of {}", j.id.0);
            assert!(!root.signal(j).exists(), "signal of {}", j.id.0);
        }
    }

    /// When a concurrent purger removed every job file first, nothing was
    /// unlinked here, so the purge returns 0 and does not sync done/.
    #[test]
    fn filesystem_purge_does_not_sync_when_a_concurrent_purger_removed_everything() {
        let root = Root::with_a_and_b();
        let first = root.job_file(&root.a);
        let gone = [root.job_file(&root.a), root.signal(&root.a), root.job_file(&root.b), root.signal(&root.b)];
        let (result, syncs) = root.purge(move |path| {
            if path == first.as_path() {
                for p in &gone {
                    fs::remove_file(p).unwrap();
                }
            }
        });
        assert_eq!(result.unwrap(), 0);
        assert!(syncs.is_empty(), "{syncs:?}");
    }

    /// An unlink that fails after an earlier job was removed surfaces as
    /// WriteFailed carrying the OS error; the earlier removal stands, and
    /// done/ is synced once for it.
    #[test]
    fn filesystem_purge_surfaces_an_unlink_failure_after_a_partial_removal() {
        if !permissions_refuse() {
            return;
        }
        let root = Root::with_a_and_b();
        let (result, syncs) = root.purge(chmod_on(root.job_file(&root.b), root.done(), 0o555));
        root.set_done_mode(0o755);
        assert_write_failed_with_os_error(&result);
        root.assert_one_done_sync(&syncs);
        assert_eq!(root.completed_ids(), vec!["b"]);
        assert!(root.signal(&root.b).exists());
        assert!(!root.job_file(&root.a).exists());
        assert!(!root.signal(&root.a).exists());
    }

    /// A failure on the first unlink removed nothing: WriteFailed, no sync,
    /// and both jobs are still listed.
    #[test]
    fn filesystem_purge_does_not_sync_when_the_first_unlink_fails() {
        if !permissions_refuse() {
            return;
        }
        let root = Root::with_a_and_b();
        root.set_done_mode(0o555);
        let (result, syncs) = root.purge(|_| {});
        root.set_done_mode(0o755);
        assert!(matches!(result, Err(QueueError::WriteFailed(_))), "{result:?}");
        assert!(syncs.is_empty(), "{syncs:?}");
        assert_eq!(root.completed_ids(), vec!["a", "b"]);
    }

    /// A signal already gone when the purge reaches it is ignored: the job
    /// still counts, and done/ is synced.
    #[test]
    fn filesystem_purge_counts_a_job_whose_signal_is_already_gone() {
        let root = Root::with_a_only();
        let (a_file, a_signal) = (root.job_file(&root.a), root.signal(&root.a));
        let (result, syncs) = root.purge(move |path| {
            if path == a_file.as_path() {
                fs::remove_file(&a_signal).unwrap();
            }
        });
        assert_eq!(result.unwrap(), 1);
        assert!(!root.job_file(&root.a).exists());
        root.assert_one_done_sync(&syncs);
    }

    /// A signal unlink failure surfaces as WriteFailed after the job file is
    /// gone; that job file removal is synced once.
    #[test]
    fn filesystem_purge_surfaces_a_signal_unlink_failure_and_still_syncs() {
        if !permissions_refuse() {
            return;
        }
        let root = Root::with_a_only();
        let (result, syncs) = root.purge(chmod_on(root.signal(&root.a), root.done(), 0o555));
        root.set_done_mode(0o755);
        assert!(matches!(result, Err(QueueError::WriteFailed(_))), "{result:?}");
        assert!(!root.job_file(&root.a).exists());
        assert!(root.signal(&root.a).exists());
        root.assert_one_done_sync(&syncs);
    }
}
