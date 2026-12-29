// novel_pool_submitter.rs — Real pool submitter: local-directory file writer
//
// References: cookbook §2.2, §2.3.
//
// DESIGN: The cookbook states the pool endpoint is a config value and
// submission is fire-and-forget with no retry obligation. The reducer that
// consumes these files (`pool_reducer::reduce`) is driven on a low cadence by the
// resident Autonomic Governor (NeuronKit). The durable landing zone is
// a local directory configured via:
//   1. LATTICE_POOL_DIR environment variable (takes priority).
//   2. Apple: <Application Support>/com.mootx01.lattice/pool/, the same path
//      the other port resolves on Apple.
//   3. Linux and Windows: <configuration>/lattice/pool/, inside the install's
//      own base directory.
//
// PARITY: the pool path agrees with the other port on Apple only. Linux and
// Windows have no counterpart there, so the pool follows the install's base
// directory instead. On Apple, both ports must reduce into ONE writable
// WordClassTable.json, or learned word-class rows diverge while the bundled
// artifacts and input bytes match. `apple_pool_directory` and
// `configured_pool_directory` are the two rules, pinned by
// `pool_directory_pin_test.rs`.
//
// Terminal state: token drained → JSON file written to pool directory →
// pool-reducer (`pool_reducer::reduce`) consumes files and merges novel
// tokens back into the WordClassTable.
//
// Use in production: call `local_dir_submitter(dir, now)` with a clock supplied
// by the host to get a Submitter that writes files to a given directory. Call
// `default_pool_dir()` to resolve the directory from env or platform default.
//
// Test / embedded-host fallback: pass `Box::new(|_| {})` as the submitter
// — documented explicitly so future agents know the no-op is intentional
// there, not a bug.
//
// FILE SIZE: over 150 lines only because of the inline tests.

#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::time::SystemTime;

mod apple_pool_directory;
mod configured_pool_directory;
mod default_pool_dir;
mod default_submitter;
mod default_table_artifact;
mod local_dir_submitter;
mod write_submission;

pub use apple_pool_directory::apple_pool_directory;
pub use configured_pool_directory::configured_pool_directory;
pub use default_pool_dir::default_pool_dir;
pub use default_submitter::default_submitter;
pub use default_table_artifact::default_table_artifact;
pub use local_dir_submitter::local_dir_submitter;

#[cfg(test)]
use write_submission::write_submission;

// ─── Default pool directory ───────────────────────────────────────────────────

/// The folder that holds the pool and the merged table inside an install's
/// own base directory, on the platforms that resolve it that way (Linux and
/// Windows). Distinct from the Apple sibling folder, whose name is the
/// product identity's `LATTICE_FOLDER` (`com.mootx01.lattice`): that one sits
/// BESIDE the install's folder under Application Support because on Apple the
/// pool is machine-wide, shared across installs.
pub const CONFIGURATION_LATTICE_FOLDER: &str = "lattice";

/// The pool folder inside whichever lattice folder applies.
pub const POOL_FOLDER: &str = "pool";

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::novel_token_cache::{PoolEntry, PoolSubmission, POOL_SUBMIT_THRESHOLD};
    use crate::word_class::WordClass;

    /// Removes the wrapped temp directory when dropped. Bind it to a named
    /// local (`_guard`, not `_`) so it lives to the end of the test and the
    /// directory is removed whether the test passes or panics.
    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Build a fixture PoolSubmission with N entries.
    fn make_submission(n: usize) -> PoolSubmission {
        let entries = (0..n)
            .map(|i| PoolEntry::new(format!("token{}", i), "NOUN"))
            .collect();
        PoolSubmission::new("1.0.0", "other", "hmm-viterbi-1", entries)
    }

    #[test]
    fn default_pool_dir_is_absolute_with_expected_suffix() {
        let _env_lock = crate::fdc_runtime::tests::POOL_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // The platform default applies only without an override: resolve it with
        // LATTICE_POOL_DIR unset, then restore the saved value before asserting.
        // Resolution only joins path segments; it creates nothing.
        let saved = std::env::var_os("LATTICE_POOL_DIR");
        std::env::remove_var("LATTICE_POOL_DIR");
        let dir = default_pool_dir();
        crate::fdc_runtime::tests::restore_pool_env(saved);
        // Guards against a relative fallback: the default must be absolute and end
        // in the lattice pool segments. On Windows the home var is %USERPROFILE%,
        // not $HOME. CI always sets a home var, so the relative fallback never
        // applies there.
        assert!(
            dir.is_absolute(),
            "default pool dir must be absolute, got {dir:?}"
        );
        // One expected tail per platform rule. macOS resolves the Apple
        // container so both ports reduce into one WordClassTable.json on a
        // Mac; Linux and Windows resolve the install's own base directory.
        let expected_tail = if cfg!(target_os = "macos") {
            format!(
                "{}/{POOL_FOLDER}",
                moot_product_identity::storage::LATTICE_FOLDER
            )
        } else if cfg!(target_os = "windows") {
            format!(
                "{}/{CONFIGURATION_LATTICE_FOLDER}/{POOL_FOLDER}",
                moot_product_identity::storage::APPLICATION_SUPPORT_FOLDER
            )
        } else {
            "mootx01/lattice/pool".to_string()
        };
        assert!(
            dir.ends_with(&expected_tail),
            "default pool dir must end with {expected_tail}, got {dir:?}"
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn default_pool_dir_roots_at_localappdata_on_windows() {
        let _env_lock = crate::fdc_runtime::tests::POOL_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // Windows must resolve under %LOCALAPPDATA%, never /tmp or a relative ".".
        if let Ok(local) = std::env::var("LATTICE_POOL_DIR") {
            if !local.is_empty() {
                return; // an override is in effect; the default path is bypassed.
            }
        }
        let dir = default_pool_dir();
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        if !local.is_empty() {
            assert!(
                dir.starts_with(&local),
                "expected pool dir under %LOCALAPPDATA% ({local}), got {dir:?}"
            );
        }
    }

    #[test]
    fn local_dir_submitter_writes_pool_file_atomically() {
        let tmp = std::env::temp_dir().join(format!(
            "lattice_pool_atomic_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos()
        ));
        let _guard = TempDirGuard(tmp.clone());
        let submission = make_submission(3);
        let submitter = local_dir_submitter(tmp.clone(), || SystemTime::UNIX_EPOCH);

        submitter(submission.clone());

        let entries: Vec<PathBuf> = fs::read_dir(&tmp)
            .expect("read pool directory")
            .map(|entry| entry.expect("read directory entry").path())
            .collect();
        assert_eq!(entries.len(), 1, "one completed pool file and no temporary residue");
        let name = entries[0].file_name().expect("pool file name").to_string_lossy();
        assert!(name.starts_with("pool_") && name.ends_with(".json"), "unexpected file: {name}");
        assert!(!name.contains(".tmp-"), "temporary files must not remain after submission");
        let decoded: PoolSubmission = serde_json::from_slice(
            &fs::read(&entries[0]).expect("read completed submission"),
        )
        .expect("pool file must contain a complete submission");
        assert_eq!(decoded, submission, "all submission metadata and entries must survive");
    }

    #[test]
    fn local_dir_submitter_creates_directory_on_first_write() {
        // Target a nested path that does not exist.
        let base = std::env::temp_dir().join(format!(
            "lattice_pool_mkdir_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos()
        ));
        let _guard = TempDirGuard(base.clone());
        let nested = base.join("a/b/c");
        assert!(!nested.exists(), "precondition: nested dir must not exist");

        let sub = make_submission(1);
        write_submission(&sub, &nested, SystemTime::UNIX_EPOCH);

        // The nested directory and one file must now exist.
        assert!(nested.exists(), "nested pool dir must be created");
        let count = fs::read_dir(&nested).unwrap().count();
        assert_eq!(count, 1, "one file written after mkdir");
    }

    #[test]
    fn local_dir_submitter_closure_wires_to_novel_token_cache() {
        // End-to-end: accumulate >= POOL_SUBMIT_THRESHOLD novel tokens via a
        // NovelTokenCache wired with local_dir_submitter, then assert a JSON
        // file appears in the pool directory.
        use crate::novel_token_cache::NovelTokenCache;

        let tmp = std::env::temp_dir().join(format!(
            "lattice_pool_e2e_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos()
        ));
        let _ = fs::remove_dir_all(&tmp);
        let _guard = TempDirGuard(tmp.clone());

        let cache = NovelTokenCache::new(
            "1.0.0",
            "other",
            "hmm-viterbi-1",
            local_dir_submitter(tmp.clone(), || SystemTime::UNIX_EPOCH),
        );

        // Accumulate exactly POOL_SUBMIT_THRESHOLD tokens — drain fires at 50.
        for i in 0..POOL_SUBMIT_THRESHOLD {
            cache.record(&format!("novelword{}", i), WordClass::Noun);
        }

        // After drain the cache is empty.
        assert_eq!(cache.count(), 0, "cache must be empty after drain");

        // A JSON file must have been written to the pool directory.
        let files: Vec<_> = fs::read_dir(&tmp)
            .expect("pool dir must exist after drain")
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(files.len(), 1, "one JSON file per drain");

        let data = fs::read(files[0].path()).unwrap();
        let sub: PoolSubmission = serde_json::from_slice(&data).unwrap();
        assert_eq!(sub.entries.len(), POOL_SUBMIT_THRESHOLD);
        assert_eq!(sub.table_version, "1.0.0");
        // Every token must be present in submission order.
        assert_eq!(sub.entries[0].token, "novelword0");
        assert_eq!(
            sub.entries[POOL_SUBMIT_THRESHOLD - 1].token,
            format!("novelword{}", POOL_SUBMIT_THRESHOLD - 1)
        );
    }

    fn pool_cap_fixture(name: &str) -> TempDirGuard {
        let dir = std::env::temp_dir().join(format!(
            "lattice_pool_{name}_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos()
        ));
        fs::create_dir(&dir).expect("create pool directory");
        let guard = TempDirGuard(dir);
        for i in 1..=499 {
            fs::write(guard.0.join(format!("pool_{i:013}_{i:08x}.json")), b"")
                .expect("create pool file");
        }
        guard
    }

    fn pool_file_count(dir: &Path) -> usize {
        fs::read_dir(dir)
            .expect("read pool directory")
            .map(|entry| entry.expect("read directory entry").file_name())
            .filter(|name| {
                let name = name.to_string_lossy();
                name.starts_with("pool_") && name.ends_with(".json")
            })
            .count()
    }

    #[test]
    fn pool_cap_skips_hidden_entries() {
        let guard = pool_cap_fixture("hidden");
        fs::write(
            guard.0.join(".pool_0000000000000_00000000.json.tmp-1-0"),
            b"",
        )
        .expect("create hidden temporary file");

        local_dir_submitter(guard.0.clone(), || SystemTime::UNIX_EPOCH)(make_submission(1));

        assert_eq!(pool_file_count(&guard.0), 500);
    }

    #[test]
    fn pool_cap_counts_visible_subdirectories() {
        let guard = pool_cap_fixture("subdirectory");
        fs::create_dir(guard.0.join("archive")).expect("create archive directory");

        local_dir_submitter(guard.0.clone(), || SystemTime::UNIX_EPOCH)(make_submission(1));

        assert_eq!(pool_file_count(&guard.0), 499);
    }
}
