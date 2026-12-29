// codechi:test zit
// word_class_version_reconcile_test.rs — Tests for the load-path half of the
// writable WordClassTable version gate (LATTICELIB_SPEC §7.2 rule 6 and §7.3).
//
// A writable artifact whose `table_version` differs from the bundled table is
// moved into `quarantine/` and replaced by a fresh copy of the bundled bytes.
// Its learned tokens are not carried over. The check runs at process start in
// `seed_global_table`, which `fdc_runtime` calls with the default artifact and
// `<pool>/quarantine`.
//
// Vectors covered here. The reducer's lazy seed (T2, T3) is in
// pool_reducer_conflict_tests.rs.
//
//   T1  stale artifact on the load path: the live table is the bundled table,
//       the artifact on disk is the bundled bytes, and the stale file sits in
//       quarantine/ with its learned token and its old version.
//   T4  bundled_table_version() equals the table_version in the bundled bytes,
//       and still does after a stale artifact is seeded live.
//   T5  an absent artifact on the load path writes nothing.
//
// The live table is process-global. Every test here holds serial's exclusive
// guard for its whole body, and the guard restores the entry table on drop.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use lattice_lib::word_class_table::{bundled_table_version, seed_global_table};
use lattice_lib::{
    default_pool_dir, default_table_artifact, global_table, PoolSubmission, WordClass,
    BUNDLED_TABLE_JSON, POOL_SUBMIT_THRESHOLD, SHARED_NOVEL_CACHE,
};

/// The stale version every planted artifact carries. `plant_artifact` refuses a
/// stale version equal to the bundled one, so a bundle bump cannot turn these
/// tests into no-ops.
const STALE_VERSION: &str = "0.9.0";

/// A noun that appears in no shipped table. It is planted as a learned token in
/// the stale artifact and must not be live after the load path runs.
const LEARNED_TOKEN: &str = "zorblaxnoun";

/// Process-local counter for temp-dir names. The directory name pairs it with
/// the PID, so separate test processes cannot collide.
static NONCE: AtomicU64 = AtomicU64::new(0);

/// Removes the wrapped temp directory when dropped. Bind it to a named local
/// (`_guard`, not `_`) so it lives to the end of the test and the directory is
/// removed whether the test passes or panics.
struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Creates an empty base directory for one test. Returns its guard and path.
fn temp_base(label: &str) -> (TempDirGuard, PathBuf) {
    let base = std::env::temp_dir().join(format!(
        "word_class_reconcile_{}_{}_{}",
        label,
        std::process::id(),
        NONCE.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create base dir");
    (TempDirGuard(base.clone()), base)
}

/// The bundled table as parsed JSON. Every expected value comes from here, so no
/// test pins the shipped version or the shipped counts as a literal.
fn bundled_json() -> serde_json::Value {
    serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table must parse")
}

/// The bundled table's `table_version`, as a string.
fn bundled_version_string() -> String {
    bundled_json()["table_version"]
        .as_str()
        .expect("table_version is a string")
        .to_string()
}

/// The string entries under `key` in a table value, as a set.
fn string_set(table: &serde_json::Value, key: &str) -> HashSet<String> {
    table[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` must be an array"))
        .iter()
        .map(|v| v.as_str().expect("entries are strings").to_string())
        .collect()
}

/// Reads a JSON file as a generic value.
fn read_json(path: &Path) -> serde_json::Value {
    let data = fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_slice(&data).expect("decode json")
}

/// Writes a writable artifact at `path`. Its header and verbs come from the
/// bundled table, its nouns are the bundled nouns plus `extra_noun`, and it is
/// stamped with `version`, which must differ from the bundled version.
fn plant_artifact(path: &Path, version: &str, extra_noun: Option<&str>) {
    let bundled = bundled_json();
    assert_ne!(version, bundled_version_string(), "a planted artifact must be stale");
    let mut nouns: Vec<String> = string_set_in_order(&bundled, "nouns");
    if let Some(noun) = extra_noun {
        nouns.push(noun.to_string());
    }
    let artifact = serde_json::json!({
        "table_version": version,
        "min_os_version": bundled["min_os_version"],
        "snapshot_date": bundled["snapshot_date"],
        "nouns": nouns,
        "verbs": bundled["verbs"],
    });
    let data = serde_json::to_vec_pretty(&artifact).expect("serialise artifact");
    fs::write(path, data).expect("plant artifact");
}

/// The string entries under `key`, in file order. Used to build a planted artifact
/// that keeps the bundled order.
fn string_set_in_order(table: &serde_json::Value, key: &str) -> Vec<String> {
    table[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` must be an array"))
        .iter()
        .map(|v| v.as_str().expect("entries are strings").to_string())
        .collect()
}

/// Asserts that the live process-global table is the bundled table: its noun and
/// verb sets equal the bundled sets exactly.
fn assert_live_is_bundled() {
    let bundled = bundled_json();
    let live = global_table();
    assert_eq!(
        live.noun_set,
        string_set(&bundled, "nouns"),
        "the live nouns must be exactly the bundled nouns"
    );
    assert_eq!(
        live.verb_set,
        string_set(&bundled, "verbs"),
        "the live verbs must be exactly the bundled verbs"
    );
}

// ─── T1. Load path: a stale artifact is quarantined, the bundled table goes live ──

#[test]
fn stale_artifact_on_load_path_is_quarantined_and_bundled_table_goes_live() {
    let _lock = crate::serial::exclusive_lock();
    let (_guard, base) = temp_base("t1_load_path");
    let artifact = base.join("WordClassTable.json");
    let quarantine = base.join("pool").join("quarantine");
    plant_artifact(&artifact, STALE_VERSION, Some(LEARNED_TOKEN));

    seed_global_table(&artifact, &quarantine);

    // The live table is the bundled table, and the learned token is not live.
    let live = global_table();
    assert!(!live.noun_set.contains(LEARNED_TOKEN), "the learned token must not be a live noun");
    assert!(!live.verb_set.contains(LEARNED_TOKEN), "the learned token must not be a live verb");
    assert_live_is_bundled();

    // The artifact on disk is now a fresh copy of the bundled bytes.
    assert_eq!(
        fs::read(&artifact).expect("the artifact must exist after the seed"),
        BUNDLED_TABLE_JSON,
        "the artifact must be the bundled bytes"
    );
    let on_disk = read_json(&artifact);
    assert_eq!(on_disk["table_version"], bundled_version_string());
    assert!(
        !string_set(&on_disk, "nouns").contains(LEARNED_TOKEN),
        "the learned token must not be in the artifact"
    );

    // The stale file moved to quarantine/, with its old version and learned token intact.
    let moved = quarantine.join("WordClassTable.json");
    assert!(moved.exists(), "the stale artifact must be moved into quarantine/");
    let stale = read_json(&moved);
    assert_eq!(stale["table_version"], STALE_VERSION, "the quarantined copy keeps its old version");
    assert!(
        string_set(&stale, "nouns").contains(LEARNED_TOKEN),
        "the quarantined copy keeps the learned token"
    );
}

#[test]
fn stale_artifact_in_isolated_pool_is_quarantined_under_pool_dir() {
    let _lock = crate::serial::exclusive_lock();
    let pool_dir = default_pool_dir();
    assert_eq!(
        pool_dir,
        PathBuf::from(std::env::var_os("LATTICE_POOL_DIR").expect("isolated pool override")),
        "the production pool path must use the test override"
    );
    let root = pool_dir.parent().expect("isolated pool has a temp root");
    assert_eq!(
        root.parent(),
        Some(Path::new(env!("CARGO_TARGET_TMPDIR"))),
        "the isolated root must sit in Cargo's test temp directory"
    );
    let artifact = default_table_artifact();
    let quarantine = default_pool_dir().join("quarantine");
    // The process shares this root; this guard removes only the files owned by this test,
    // on panic too (the Swift twin uses defer). It is armed only after the paths are proven
    // under the temp root, so a failed path assert can never delete a file outside it.
    // Cleanup failures are asserted on success only, since a second panic during unwinding
    // would abort the process.
    struct TransientFiles {
        artifact: PathBuf,
        quarantine: PathBuf,
    }
    impl Drop for TransientFiles {
        fn drop(&mut self) {
            let artifact = fs::remove_file(&self.artifact);
            let quarantine = fs::remove_dir_all(&self.quarantine);
            if !std::thread::panicking() {
                artifact.expect("clean up reseeded artifact");
                quarantine.expect("clean up quarantine directory");
            }
        }
    }
    assert!(artifact.starts_with(root), "the artifact must stay under the temp root");
    assert!(quarantine.starts_with(root), "quarantine must stay under the temp root");
    assert_eq!(artifact, root.join("WordClassTable.json"));
    let _transient = TransientFiles { artifact: artifact.clone(), quarantine: quarantine.clone() };
    plant_artifact(&artifact, STALE_VERSION, Some(LEARNED_TOKEN));
    let stale_bytes = fs::read(&artifact).expect("read planted artifact");

    // Exercise the same default-path call as the production runtime initializer.
    seed_global_table(&default_table_artifact(), &default_pool_dir().join("quarantine"));

    let quarantined = quarantine.join("WordClassTable.json");
    assert_eq!(fs::read(&quarantined).expect("read quarantined artifact"), stale_bytes);
    let stale = read_json(&quarantined);
    assert_eq!(stale["table_version"], STALE_VERSION);
    assert!(string_set(&stale, "nouns").contains(LEARNED_TOKEN));
    assert_eq!(fs::read(&artifact).expect("read reseeded artifact"), BUNDLED_TABLE_JSON);
    assert_eq!(read_json(&artifact)["table_version"], bundled_version_string());
    assert_live_is_bundled();
}

// ─── T4. The bundled version is the bundled bytes' version, before and after a seed ──

#[test]
fn bundled_table_version_matches_bundled_bytes_and_survives_stale_seed() {
    let _lock = crate::serial::exclusive_lock();
    let expected = bundled_version_string();
    assert_ne!(expected, STALE_VERSION, "the stale version must differ from the bundled one");
    assert_eq!(
        bundled_table_version(),
        expected,
        "bundled_table_version must equal the table_version in the bundled bytes"
    );

    let (_guard, base) = temp_base("t4_version");
    let artifact = base.join("WordClassTable.json");
    let quarantine = base.join("pool").join("quarantine");
    plant_artifact(&artifact, STALE_VERSION, Some(LEARNED_TOKEN));
    seed_global_table(&artifact, &quarantine);

    // WordClassTableCache has no table-version field, so Rust cannot assert Swift's
    // stale live version. fdc_runtime fixes the process cache's stamp at startup
    // with init_shared_cache(&bundled_table_version()), independent of live swaps.
    assert_eq!(
        bundled_table_version(),
        expected,
        "reconciling a stale artifact must not change the bundled version"
    );
    let pool_dir = default_pool_dir();
    let before: HashSet<PathBuf> = fs::read_dir(&pool_dir)
        .expect("list isolated pool before recording")
        .map(|entry| entry.expect("read pool entry").path())
        .collect();
    let cache = SHARED_NOVEL_CACHE.get().expect("serial initializes the real shared cache");
    let probe_nonce = NONCE.fetch_add(1, Ordering::Relaxed);
    for i in 0..POOL_SUBMIT_THRESHOLD {
        cache.record(&format!("stampprobe{probe_nonce}_{i}"), WordClass::Noun);
    }
    let new_submissions: Vec<PathBuf> = fs::read_dir(&pool_dir)
        .expect("list isolated pool after recording")
        .map(|entry| entry.expect("read pool entry").path())
        .filter(|path| {
            !before.contains(path)
                && path.is_file()
                && path.file_name().and_then(|name| name.to_str())
                    .map(|name| name.starts_with("pool_") && name.ends_with(".json"))
                    .unwrap_or(false)
        })
        .collect();
    assert_eq!(new_submissions.len(), 1, "the threshold drain must submit exactly once");
    let submission: PoolSubmission = serde_json::from_slice(
        &fs::read(&new_submissions[0]).expect("read stamped submission")
    ).expect("decode stamped submission");
    // Pending entries can come from other tests, but this exclusive guard prevents
    // concurrent records: record drains exactly at the threshold, even with a backlog.
    assert_eq!(submission.entries.len(), POOL_SUBMIT_THRESHOLD);
    assert_eq!(submission.table_version, bundled_table_version());
    fs::remove_file(&new_submissions[0]).expect("clean up stamped submission");
}

// ─── T5. Load path: an absent artifact is a no-op ────────────────────────────────

#[test]
fn absent_artifact_on_load_path_writes_nothing() {
    let _lock = crate::serial::exclusive_lock();
    let (_guard, base) = temp_base("t5_absent");
    let artifact = base.join("WordClassTable.json");
    let quarantine = base.join("pool").join("quarantine");

    seed_global_table(&artifact, &quarantine);

    assert!(!artifact.exists(), "no artifact may be created");
    assert!(!quarantine.exists(), "no quarantine directory may be created");
    let entries = fs::read_dir(&base).expect("read base dir").count();
    assert_eq!(entries, 0, "nothing at all may be written under the base directory");
    assert_live_is_bundled();
}
