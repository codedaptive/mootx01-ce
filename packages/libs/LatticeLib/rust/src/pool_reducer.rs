// pool_reducer.rs — Pool-to-table merger (cookbook §10)
//
// Consumes PoolSubmission JSON files from the pool directory and merges
// qualifying novel tokens into the WordClassTable artifact.
//
// DESIGN CHOICES:
//
//   1. Version gate: submission `table_version` must match the bundled table's
//      `table_version`. Mismatch → quarantined (cookbook §2.3).
//
//   2. Dedup within the reducer run: first-occurrence wins per lowercased
//      token. Files sort by the clamped 13-digit epoch-ms field, then the random
//      8-hex suffix. Equal millisecond fields use lexical, not temporal, order.
//
//   3. Table-resident tokens are skipped (already classified; no-op).
//
//   4. Only NOUN and VERB tags expand the table. OTHER tags are valid entries
//      but do not expand the noun or verb set.
//
//   5. Frequency threshold is 1 (any single qualified observation merges).
//
//   6. Merge target: the writable table artifact, seeded and version-reconciled
//      from the bundled resource before merging. The reducer uses the bundled
//      table's schema and version. The snapshot_date is advanced to `now`;
//      min_os_version is preserved from the reconciled table.
//
//   7. Archive / drain: consumed (valid, processed) submission files are
//      moved to `pool_dir/archive/` so re-running the reducer is idempotent.
//      Quarantined files are moved to `pool_dir/quarantine/`.
//      A drained pool merges no tokens; artifact reconciliation still runs.
//
// Public entry point:
//
//   pub fn reduce(
//       pool_dir: &Path, table_artifact: &Path, now: &str, max_files: usize
//   ) -> Result<PoolReduceResult, PoolReducerError>
//
// `now` is an ISO 8601 date string (YYYY-MM-DD), injected for determinism.
//
// `max_files` caps how many submission files this run drains — the OLDEST
// `max_files` by filename (chronological). A backlog larger than the cap drains
// over successive runs (bounded near-realtime drain: the governor calls this
// synchronously on its tick, so an unbounded pass would stall the tick). Pass
// `usize::MAX` to drain the whole pool in one pass (operator/CLI/test use).
//
// Current trigger host: `NeuronKit::AutonomicGovernor` or an operator CLI
// in ARIA_MCP. Do NOT invoke from the hot word_class path.
//
// FILE SIZE: over 150 lines only because of the inline tests.

#[cfg(test)]
use std::collections::HashSet;
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[cfg(test)]
use crate::novel_token_cache::PoolSubmission;
// PoolEntry is only used in the #[cfg(test)] helpers below; the import lives
// at module level to avoid a duplicate import inside the test module.
#[allow(unused_imports)]
use crate::novel_token_cache::PoolEntry;
#[cfg(test)]
use crate::word_class_table::BUNDLED_TABLE_JSON;

mod atomic_temp_path;
mod display_for_pool_reducer_error;
mod enumerate_pool_files;
mod load_table;
mod move_file;
mod pool_reduce_result;
mod pool_reduce_result_impl;
mod pool_reducer_error;
mod reconcile_writable_artifact;
mod reduce;
mod seed_writable_artifact_if_absent;
mod write_atomic;
mod write_table;

pub use pool_reduce_result::PoolReduceResult;
pub use pool_reducer_error::PoolReducerError;
pub(crate) use reconcile_writable_artifact::reconcile_writable_artifact;
pub use reduce::reduce;
pub(crate) use write_atomic::write_atomic;

#[cfg(test)]
use atomic_temp_path::atomic_temp_path;
#[cfg(test)]
use enumerate_pool_files::enumerate_pool_files;
#[cfg(test)]
use write_table::write_table;

// ─── WordClassTable JSON model ────────────────────────────────────────────────

/// The on-disk shape of WordClassTable.json. This internal model lets the file
/// round-trip without touching `word_class_table.rs` (the in-memory runtime
/// cache).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TableArtifact {
    table_version: String,
    min_os_version: String,
    snapshot_date: String,
    nouns: Vec<String>,
    verbs: Vec<String>,
}

// ─── Unit tests ───────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    // ─── Helpers ──────────────────────────────────────────────────────────────

    /// The bundled table's `table_version`, read from the embedded bytes. Fixture
    /// tables and submissions carry this version, so the version gate and the
    /// reseed step of the reducer leave them alone.
    fn bundled_version() -> String {
        let table: TableArtifact =
            serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table must parse");
        table.table_version
    }

    /// A minimal fixture table JSON, stamped with the bundled version.
    fn fixture_table_json() -> String {
        serde_json::json!({
            "table_version": bundled_version(),
            "min_os_version": "17.0",
            "snapshot_date": "2026-01-01",
            "nouns": ["dog", "house"],
            "verbs": ["run", "eat"]
        })
        .to_string()
    }

    const FIXTURE_NOW: &str = "2026-06-12";

    /// Process-local counter for temp-dir nonces, independent of clock resolution.
    /// The directory name pairs this counter with the PID so nextest's separate
    /// test processes cannot collide when each process starts its counter at zero.
    static NONCE: AtomicU64 = AtomicU64::new(0);

    fn nonce() -> u64 {
        NONCE.fetch_add(1, Ordering::Relaxed)
    }

    /// Removes the wrapped temp directory when dropped. Bind it to a named
    /// local (`_guard`, not `_`) so it lives to the end of the test and the
    /// directory is removed whether the test passes or panics.
    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Creates a temp dir, writes the fixture table file, returns
    /// (guard, pool_dir, table_path). Dropping the guard removes the dir.
    fn setup_fixture() -> (TempDirGuard, PathBuf, PathBuf) {
        let pool_dir = std::env::temp_dir()
            .join(format!("pool_reducer_test_{}_{}", std::process::id(), nonce()));
        let _ = fs::remove_dir_all(&pool_dir);
        fs::create_dir_all(&pool_dir).expect("create pool dir");
        let table_path = pool_dir.join("WordClassTable.json");
        fs::write(&table_path, fixture_table_json()).expect("write fixture table");
        (TempDirGuard(pool_dir.clone()), pool_dir, table_path)
    }

    fn write_submission(submission: &PoolSubmission, dir: &Path, name: &str) {
        let data = serde_json::to_vec_pretty(submission).expect("serialise");
        fs::write(dir.join(name), data).expect("write pool file");
    }

    fn make_submission(table_version: &str, entries: Vec<(&str, &str)>) -> PoolSubmission {
        let pool_entries = entries
            .into_iter()
            .map(|(tok, tag)| PoolEntry::new(tok, tag))
            .collect();
        PoolSubmission::new(table_version, "other", "hmm-viterbi-1", pool_entries)
    }

    fn read_table(path: &Path) -> TableArtifact {
        let data = fs::read(path).expect("read table");
        serde_json::from_slice(&data).expect("decode table")
    }

    fn count_files_in(dir: &Path, subdir: &str) -> usize {
        let sub = dir.join(subdir);
        if !sub.exists() {
            return 0;
        }
        fs::read_dir(&sub)
            .map(|rd| rd.filter_map(|e| e.ok()).count())
            .unwrap_or(0)
    }

    #[test]
    fn table_write_replaces_artifact_without_writing_in_place() {
        let (_guard, pool_dir, table_path) = setup_fixture();
        let original_bytes = fs::read(&table_path).expect("read fixture bytes");
        let observer = pool_dir.join("observer.json");
        // A hard link observes writes to the artifact's inode, but not an atomic replacement.
        fs::hard_link(&table_path, &observer).expect("hard-link observer to artifact");
        let submission = make_submission(&bundled_version(), vec![("quasar", "NOUN")]);
        write_submission(&submission, &pool_dir, "pool_atomic.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        assert_eq!(result.consumed, 1);
        assert_eq!(result.nouns_added, 1);
        assert_eq!(
            fs::read(&observer).expect("read observer"),
            original_bytes,
            "replacing the artifact must not write through its hard link"
        );
        let merged = read_table(&table_path);
        assert_eq!(merged.nouns, vec!["dog", "house", "quasar"]);
        assert_eq!(merged.verbs, vec!["eat", "run"]);
        assert_eq!(merged.table_version, bundled_version());
        assert_eq!(merged.snapshot_date, FIXTURE_NOW);
        let remaining: HashSet<PathBuf> = fs::read_dir(&pool_dir)
            .expect("read artifact directory")
            .map(|entry| entry.expect("read directory entry").path())
            .collect();
        assert_eq!(
            remaining,
            HashSet::from([
                table_path,
                observer,
                pool_dir.join("archive"),
                pool_dir.join("quarantine"),
            ]),
            "successful replacement must leave no temporary file"
        );
    }

    #[test]
    fn atomic_table_write_failure_leaves_no_temp_file() {
        let (_guard, pool_dir, table_path) = setup_fixture();
        let target = pool_dir.join("blocked_artifact");
        fs::create_dir(&target).expect("create directory at write target");
        let marker = target.join("marker.txt");
        fs::write(&marker, b"directory stays intact").expect("write directory marker");
        let before: HashSet<PathBuf> = fs::read_dir(&pool_dir)
            .expect("read artifact parent")
            .map(|entry| entry.expect("read directory entry").path())
            .collect();

        // Renaming a file onto a directory fails even when tests run as root.
        let result = write_table(&target, &read_table(&table_path));

        assert!(matches!(result, Err(PoolReducerError::TableWriteFailed(_))));
        assert!(target.is_dir());
        assert_eq!(fs::read(&marker).expect("read directory marker"), b"directory stays intact");
        let target_entries: Vec<PathBuf> = fs::read_dir(&target)
            .expect("read target directory")
            .map(|entry| entry.expect("read target entry").path())
            .collect();
        assert_eq!(target_entries, vec![marker], "the directory must stay untouched");
        let after: HashSet<PathBuf> = fs::read_dir(&pool_dir)
            .expect("read artifact parent after failed write")
            .map(|entry| entry.expect("read directory entry").path())
            .collect();
        assert_eq!(after, before, "failed replacement must clean up its temporary file");
    }

    #[test]
    fn atomic_temp_name_is_never_enumerated_as_a_pool_file() {
        let (_guard, pool_dir, table_path) = setup_fixture();
        let pid = std::process::id();
        let n = nonce();
        let temp_path = atomic_temp_path(&pool_dir.join("pool_x.json"), pid, n)
            .expect("build pool temporary path");
        assert_eq!(temp_path, pool_dir.join(format!(".pool_x.json.tmp-{pid}-{n}")));
        assert_eq!(
            atomic_temp_path(&table_path, pid, n).expect("build table temporary path"),
            pool_dir.join(format!(".WordClassTable.json.tmp-{pid}-{n}"))
        );
        // An in-progress write can contain incomplete JSON; the reducer must ignore it.
        fs::write(&temp_path, b"{").expect("plant incomplete temporary file");
        let ready_path = pool_dir.join("pool_ready.json");
        fs::write(&ready_path, b"{}").expect("plant completed pool file");

        assert_eq!(
            enumerate_pool_files(&pool_dir).expect("enumerate pool directory"),
            vec![ready_path],
            "enumeration must include the completed pool file, never its temporary sibling"
        );
    }

    #[test]
    fn atomic_pool_file_write_failure_leaves_no_entry() {
        let (_guard, pool_dir, _table_path) = setup_fixture();
        let target = pool_dir.join("pool_x.json");
        fs::create_dir(&target).expect("create directory at pool write target");
        let marker = target.join("marker.txt");
        fs::write(&marker, b"directory stays intact").expect("write directory marker");
        let before: HashSet<PathBuf> = fs::read_dir(&pool_dir)
            .expect("read pool directory")
            .map(|entry| entry.expect("read directory entry").path())
            .collect();

        // A directory target forces the final rename to fail, even under root.
        assert!(write_atomic(&target, b"{}").is_err());

        assert!(target.is_dir());
        assert_eq!(fs::read(&marker).expect("read directory marker"), b"directory stays intact");
        let target_entries: Vec<PathBuf> = fs::read_dir(&target)
            .expect("read target directory")
            .map(|entry| entry.expect("read target entry").path())
            .collect();
        assert_eq!(target_entries, vec![marker], "the directory must stay untouched");
        let after: HashSet<PathBuf> = fs::read_dir(&pool_dir)
            .expect("read pool directory after failed write")
            .map(|entry| entry.expect("read directory entry").path())
            .collect();
        assert_eq!(after, before, "failed replacement must leave no new pool or temporary entry");
    }

    // ─── 1. Novel-token learning loop (force-test) ────────────────────────────

    #[test]
    fn novel_token_learning_loop() {
        // Force-test: "quasar" is not in the fixture table. After reduction it
        // must be in the noun set — the novel-token learning loop closes.
        let (_guard, pool_dir, table_path) = setup_fixture();

        let pre = read_table(&table_path);
        assert!(!pre.nouns.contains(&"quasar".to_string()));

        // Land one submission with novel tokens.
        let sub = make_submission(
            &bundled_version(),
            vec![("quasar", "NOUN"), ("nebula", "NOUN"), ("orbit", "VERB")],
        );
        write_submission(&sub, &pool_dir, "pool_a.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX)
            .expect("reduce must not error");

        assert_eq!(result.consumed, 1);
        assert_eq!(result.quarantined, 0);
        assert_eq!(result.nouns_added, 2);
        assert_eq!(result.verbs_added, 1);

        let post = read_table(&table_path);
        assert!(post.nouns.contains(&"quasar".to_string()), "quasar must be in noun set");
        assert!(post.nouns.contains(&"nebula".to_string()), "nebula must be in noun set");
        assert!(post.verbs.contains(&"orbit".to_string()), "orbit must be in verb set");
        assert!(post.nouns.contains(&"dog".to_string()));
        assert!(post.verbs.contains(&"run".to_string()));
    }

    // ─── 2. Idempotent re-run ─────────────────────────────────────────────────

    #[test]
    fn idempotent_rerun() {
        let (_guard, pool_dir, table_path) = setup_fixture();

        // First run on empty pool.
        let r1 = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");
        assert!(r1.is_noop(), "empty pool must be no-op");

        // Land one submission.
        let sub = make_submission(&bundled_version(), vec![("pulsar", "NOUN")]);
        write_submission(&sub, &pool_dir, "pool_b.json");
        let r2 = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");
        assert_eq!(r2.consumed, 1);
        assert_eq!(r2.nouns_added, 1);

        // Re-run on drained pool must be no-op.
        let r3 = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");
        assert!(r3.is_noop(), "second run on drained pool must be no-op");
        assert_eq!(r3.nouns_added, 0);
    }

    // ─── 2b. Batch cap bounds the drain (bounded near-realtime backlog drain) ──

    #[test]
    fn batch_cap_drains_oldest_first_over_multiple_runs() {
        // A backlog larger than `max_files` drains the OLDEST submissions first,
        // `max_files` per run, leaving the rest on disk.
        let (_guard, pool_dir, table_path) = setup_fixture();

        // Three submissions; filename order (pool_a < pool_b < pool_c) is the
        // chronological order the reducer sorts by (oldest wins).
        write_submission(&make_submission(&bundled_version(), vec![("alpha", "NOUN")]), &pool_dir, "pool_a.json");
        write_submission(&make_submission(&bundled_version(), vec![("bravo", "NOUN")]), &pool_dir, "pool_b.json");
        write_submission(&make_submission(&bundled_version(), vec![("charlie", "NOUN")]), &pool_dir, "pool_c.json");

        // First run drains only the two oldest.
        let r1 = reduce(&pool_dir, &table_path, FIXTURE_NOW, 2).expect("reduce");
        assert_eq!(r1.consumed, 2, "batch cap must bound the drain to 2 files");
        assert!(pool_dir.join("pool_c.json").exists(), "the newest submission stays for the next run");
        assert!(!pool_dir.join("pool_a.json").exists(), "oldest was consumed (archived)");
        let mid = read_table(&table_path);
        assert!(mid.nouns.contains(&"alpha".to_string()));
        assert!(mid.nouns.contains(&"bravo".to_string()));
        assert!(!mid.nouns.contains(&"charlie".to_string()), "the deferred file's token is not yet merged");

        // Second run drains the remainder — no backlog can wedge the drainer.
        let r2 = reduce(&pool_dir, &table_path, FIXTURE_NOW, 2).expect("reduce");
        assert_eq!(r2.consumed, 1, "the remaining file drains on the next run");
        assert!(!pool_dir.join("pool_c.json").exists(), "backlog fully drained");
        assert!(read_table(&table_path).nouns.contains(&"charlie".to_string()));
    }

    // ─── 3. Malformed submission quarantined ──────────────────────────────────

    #[test]
    fn malformed_submission_quarantined() {
        let (_guard, pool_dir, table_path) = setup_fixture();

        // Write a malformed file.
        fs::write(pool_dir.join("pool_bad.json"), b"not json {{{{")
            .expect("write bad file");

        // Write one valid file.
        let good = make_submission(&bundled_version(), vec![("photon", "NOUN")]);
        write_submission(&good, &pool_dir, "pool_good.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        assert_eq!(result.consumed, 1, "valid file consumed");
        assert_eq!(result.quarantined, 1, "malformed file quarantined");
        assert_eq!(result.nouns_added, 1, "photon added");

        assert_eq!(count_files_in(&pool_dir, "quarantine"), 1);
        assert_eq!(count_files_in(&pool_dir, "archive"), 1);

        // Pool root must have no pool_ files.
        let pool_files: Vec<_> = fs::read_dir(&pool_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                let n = e.file_name();
                let s = n.to_string_lossy();
                s.starts_with("pool_") && s.ends_with(".json")
            })
            .collect();
        assert!(pool_files.is_empty(), "pool root must be drained");
    }

    // ─── 4. Dedup across submissions ─────────────────────────────────────────

    #[test]
    fn dedup_across_submissions() {
        let (_guard, pool_dir, table_path) = setup_fixture();

        // Two files both containing "comet".
        let s1 = make_submission(&bundled_version(), vec![("comet", "NOUN")]);
        let s2 = make_submission(&bundled_version(), vec![("comet", "NOUN")]);
        write_submission(&s1, &pool_dir, "pool_a.json");
        write_submission(&s2, &pool_dir, "pool_b.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        assert_eq!(result.consumed, 2);
        assert_eq!(result.nouns_added, 1, "comet added exactly once");
        assert!(result.skipped >= 1, "second occurrence skipped");

        let table = read_table(&table_path);
        let comet_count = table.nouns.iter().filter(|n| n.as_str() == "comet").count();
        assert_eq!(comet_count, 1, "comet appears exactly once in noun set");
    }

    // ─── 5. Version mismatch quarantined ─────────────────────────────────────

    #[test]
    fn version_mismatch_quarantined() {
        let (_guard, pool_dir, table_path) = setup_fixture();

        let stale = make_submission("0.9.0", vec![("asteroid", "NOUN")]);
        write_submission(&stale, &pool_dir, "pool_stale.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        assert_eq!(result.consumed, 0);
        assert_eq!(result.quarantined, 1, "stale submission quarantined");
        assert_eq!(result.nouns_added, 0);

        let table = read_table(&table_path);
        assert!(!table.nouns.contains(&"asteroid".to_string()));
    }

    // ─── 6. OTHER tag does not expand table ──────────────────────────────────

    #[test]
    fn other_tag_skipped() {
        let (_guard, pool_dir, table_path) = setup_fixture();

        let sub = make_submission(
            &bundled_version(),
            vec![("the", "OTHER"), ("quickly", "OTHER"), ("galaxy", "NOUN")],
        );
        write_submission(&sub, &pool_dir, "pool_other.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        assert_eq!(result.nouns_added, 1, "only galaxy added");
        assert_eq!(result.verbs_added, 0);
        assert!(result.skipped >= 2, "the and quickly skipped");

        let table = read_table(&table_path);
        assert!(table.nouns.contains(&"galaxy".to_string()));
        assert!(!table.nouns.contains(&"the".to_string()));
        assert!(!table.nouns.contains(&"quickly".to_string()));
    }

    // ─── 7. Table-resident tokens skipped ────────────────────────────────────

    #[test]
    fn table_resident_tokens_skipped() {
        let (_guard, pool_dir, table_path) = setup_fixture();

        // "dog" and "run" are in fixture table.
        let sub = make_submission(
            &bundled_version(),
            vec![("dog", "NOUN"), ("run", "VERB"), ("meteor", "NOUN")],
        );
        write_submission(&sub, &pool_dir, "pool_resident.json");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        assert_eq!(result.nouns_added, 1, "only meteor added");
        assert_eq!(result.verbs_added, 0, "run already resident");
        assert!(result.skipped >= 2, "dog and run skipped");

        let table = read_table(&table_path);
        let dog_count = table.nouns.iter().filter(|n| n.as_str() == "dog").count();
        assert_eq!(dog_count, 1, "dog appears exactly once");
    }

    // ─── 9. Absent pool directory is no-op ───────────────────────────────────

    #[test]
    fn absent_pool_directory_is_noop() {
        // Table file exists but pool dir does not.
        // PID + counter: the counter restarts at zero in every test process.
        let base = std::env::temp_dir()
            .join(format!("pool_reducer_absent_{}_{}", std::process::id(), nonce()));
        let _guard = TempDirGuard(base.clone());
        let table_path = base.join("WordClassTable.json");
        let pool_dir = base.join("pool_that_does_not_exist");

        fs::create_dir_all(&base).expect("create base");
        fs::write(&table_path, fixture_table_json()).expect("write table");

        let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");
        assert!(result.is_noop(), "absent pool dir must be no-op");
    }

    // ─── 10. No mutation when only quarantine (no consumed) ──────────────────

    #[test]
    fn no_artifact_write_when_only_quarantined() {
        // All files are stale-versioned: consumed == 0, so the artifact must
        // not be rewritten (snapshot_date stays "2026-01-01").
        let (_guard, pool_dir, table_path) = setup_fixture();

        let stale = make_submission("0.0.1", vec![("comet", "NOUN")]);
        write_submission(&stale, &pool_dir, "pool_stale.json");

        reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce");

        let table = read_table(&table_path);
        assert_eq!(
            table.snapshot_date, "2026-01-01",
            "snapshot_date must not change when nothing consumed"
        );
    }
}
