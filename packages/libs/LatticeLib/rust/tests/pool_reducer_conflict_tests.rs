// codechi:test zit
// pool_reducer_conflict_tests.rs — Integration force-tests for the
// PoolReducer merge-conflict policy (cookbook §10; LATTICELIB_INTERFACE
// "Merge rules" / LWW-style first-occurrence-wins).
//
// These tests assert the FORMAL conflict-resolution policy of the pool
// reducer through the PUBLIC crate API only (`lattice_lib::pool_reducer::reduce`,
// `PoolReduceResult`, `PoolSubmission`, `PoolEntry`). They assert the
// documented outcomes of that policy.
//
// Policy under test (run-global first-occurrence-wins):
//   - Files are processed lexicographically by name. Submitter names sort by
//     the clamped 13-digit epoch-ms field, then the random 8-hex suffix.
//   - The FIRST occurrence of a lowercased token across the whole run wins;
//     its tag is fixed at that point. Later occurrences (even with a different
//     tag) are skipped duplicates — never double-counted, never re-tagged.
//   - Within a single file, entry order decides first-occurrence.
//   - A token already resident in the bundled/seed table is never reclassified.
//   - Only NOUN/VERB tags expand the table.
//   - Version gate: a submission must carry the bundled table_version. A
//     writable artifact stamped with another version is moved to
//     pool/quarantine/ and replaced by a fresh bundled copy before the merge
//     (section 5 below).
//
// The reducer's TableArtifact type is private, so these integration tests
// re-read the on-disk WordClassTable.json as a serde_json::Value to inspect
// the noun/verb sets, the same public artifact the runtime loads.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use lattice_lib::novel_token_cache::{PoolEntry, PoolSubmission};
use lattice_lib::pool_reducer::reduce;
use lattice_lib::BUNDLED_TABLE_JSON;

// ─── Fixtures / helpers ─────────────────────────────────────────────────────

/// The bundled table's `table_version`, read from the embedded bytes. Fixture
/// tables and submissions carry this version, so the version gate and the
/// reseed step leave them alone.
fn bundled_version() -> String {
    let table: serde_json::Value =
        serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table must parse");
    table["table_version"]
        .as_str()
        .expect("table_version is a string")
        .to_string()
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

/// Deterministic injected `now` (2026-06-12).
const FIXTURE_NOW: &str = "2026-06-12";

/// Unique suffix from SystemTime nanoseconds to keep temp dirs isolated.
fn nonce() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

/// Removes the wrapped temp directory when dropped. Bind it to a named local
/// (`_guard`, not `_`) so it lives to the end of the test and the directory is
/// removed whether the test passes or panics.
struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Creates a temp dir, writes the fixture table file, returns
/// (guard, pool_dir, table_path). Dropping the guard removes the dir.
fn setup_fixture(label: &str) -> (TempDirGuard, PathBuf, PathBuf) {
    // The PID isolates concurrent worktrees even if their clock nonces coincide.
    let pool_dir = std::env::temp_dir().join(format!(
        "pool_reducer_conflict_{}_{}_{}",
        label,
        std::process::id(),
        nonce()
    ));
    let _ = fs::remove_dir_all(&pool_dir);
    fs::create_dir_all(&pool_dir).expect("create pool dir");
    let table_path = pool_dir.join("WordClassTable.json");
    fs::write(&table_path, fixture_table_json()).expect("write fixture table");
    (TempDirGuard(pool_dir.clone()), pool_dir, table_path)
}

fn write_submission(submission: &PoolSubmission, dir: &Path, name: &str) {
    let data = serde_json::to_vec_pretty(submission).expect("serialise submission");
    fs::write(dir.join(name), data).expect("write pool file");
}

fn make_submission(table_version: &str, entries: Vec<(&str, &str)>) -> PoolSubmission {
    let pool_entries = entries
        .into_iter()
        .map(|(tok, tag)| PoolEntry::new(tok, tag))
        .collect();
    PoolSubmission::new(table_version, "apple", "15.0.0", pool_entries)
}

/// Reads the on-disk artifact and returns its noun list (lowercased strings).
/// The reducer's TableArtifact type is private; we parse the public JSON.
fn read_nouns(path: &Path) -> Vec<String> {
    read_string_array(path, "nouns")
}

fn read_verbs(path: &Path) -> Vec<String> {
    read_string_array(path, "verbs")
}

fn read_string_array(path: &Path, key: &str) -> Vec<String> {
    let data = fs::read(path).expect("read table");
    let value: serde_json::Value = serde_json::from_slice(&data).expect("decode table json");
    value[key]
        .as_array()
        .expect("array")
        .iter()
        .map(|v| v.as_str().expect("string").to_string())
        .collect()
}

// ─── 1. Same token NOUN in earlier file, VERB in later file (cross-file) ─────

#[test]
fn same_token_noun_and_verb_across_files() {
    // Run-global first-occurrence-wins, files processed in filename-chronological
    // order. "spark" is NOUN in the earlier-named file (pool_a) and VERB in the
    // later-named file (pool_b). pool_a sorts before pool_b, so the NOUN
    // occurrence is seen first and wins; the later VERB occurrence is a skipped
    // duplicate. The token is added exactly once and lands only in the noun set.
    let (_guard, pool_dir, table_path) = setup_fixture("noun_verb_conflict");

    let file_a = make_submission(&bundled_version(), vec![("spark", "NOUN")]);
    let file_b = make_submission(&bundled_version(), vec![("spark", "VERB")]);
    // pool_a < pool_b lexicographically → pool_a processed first.
    write_submission(&file_a, &pool_dir, "pool_a.json");
    write_submission(&file_b, &pool_dir, "pool_b.json");

    let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce must not error");

    // Expected outcomes of the policy above.
    assert_eq!(result.consumed, 2, "both files consumed");
    assert_eq!(
        result.nouns_added, 1,
        "spark added exactly once, as a noun (earlier file wins)"
    );
    assert_eq!(
        result.verbs_added, 0,
        "later-file VERB occurrence does not expand the verb set"
    );
    assert_eq!(
        result.skipped, 1,
        "later-file VERB occurrence of spark is a skipped duplicate"
    );

    // Winning tag is pinned: spark in noun set, NOT verb set.
    let nouns = read_nouns(&table_path);
    let verbs = read_verbs(&table_path);
    assert!(
        nouns.contains(&"spark".to_string()),
        "spark must be in the noun set (NOUN tag from pool_a wins)"
    );
    assert!(
        !verbs.contains(&"spark".to_string()),
        "spark must NOT be in the verb set (VERB tag from pool_b loses)"
    );
    // Not double-counted.
    let spark_count = nouns.iter().filter(|n| n.as_str() == "spark").count();
    assert_eq!(spark_count, 1, "spark appears exactly once in the noun set");
}

// ─── 2. Same token twice within one file (intra-file) ────────────────────────

#[test]
fn same_token_twice_in_one_file() {
    // First-occurrence-wins applies within a single file's entry order.
    // "quasar" appears twice in one submission: first NOUN, then VERB. The
    // first (NOUN) occurrence wins; the second (VERB) is a skipped duplicate.
    // Exactly one table entry results, in the noun set, with no duplicate.
    let (_guard, pool_dir, table_path) = setup_fixture("intra_file_conflict");

    let submission = make_submission(
        &bundled_version(),
        vec![("quasar", "NOUN"), ("quasar", "VERB")],
    );
    write_submission(&submission, &pool_dir, "pool_intra.json");

    let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce must not error");

    assert_eq!(result.consumed, 1, "single file consumed");
    assert_eq!(
        result.nouns_added, 1,
        "quasar added exactly once, as a noun (first occurrence wins)"
    );
    assert_eq!(
        result.verbs_added, 0,
        "second (VERB) occurrence does not expand the verb set"
    );
    assert_eq!(
        result.skipped, 1,
        "second occurrence of quasar within the file is a skipped duplicate"
    );

    let nouns = read_nouns(&table_path);
    let verbs = read_verbs(&table_path);
    assert!(
        nouns.contains(&"quasar".to_string()),
        "quasar must be in the noun set (first NOUN occurrence wins)"
    );
    assert!(
        !verbs.contains(&"quasar".to_string()),
        "quasar must NOT be in the verb set"
    );
    let quasar_count = nouns.iter().filter(|n| n.as_str() == "quasar").count();
    assert_eq!(
        quasar_count, 1,
        "quasar appears exactly once — no duplicate table entry"
    );
}

// ─── 3. Older file vs newer file conflict (filename-chronological-first wins) ─

#[test]
fn older_file_wins_over_newer_file() {
    // Same token in an older-named and a newer-named file, with DIFFERENT tags
    // so the winner is observable. These hand-written ISO8601 fixture names
    // sort chronologically; submitter names use clamped 13-digit epoch ms with
    // a random 8-hex suffix for lexical ties. "ripple" is NOUN in the older file
    // (2026-06-10) and VERB in the newer file (2026-06-11); the older NOUN wins.
    let (_guard, pool_dir, table_path) = setup_fixture("older_vs_newer");

    let older = make_submission(&bundled_version(), vec![("ripple", "NOUN")]);
    let newer = make_submission(&bundled_version(), vec![("ripple", "VERB")]);
    write_submission(&older, &pool_dir, "pool_2026-06-10_001.json");
    write_submission(&newer, &pool_dir, "pool_2026-06-11_001.json");

    let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce must not error");

    assert_eq!(result.consumed, 2, "both files consumed");
    assert_eq!(
        result.nouns_added, 1,
        "ripple added once, as a noun (older file wins)"
    );
    assert_eq!(
        result.verbs_added, 0,
        "newer-file VERB occurrence loses"
    );
    assert_eq!(result.skipped, 1, "newer occurrence is a skipped duplicate");

    let nouns = read_nouns(&table_path);
    let verbs = read_verbs(&table_path);
    assert!(
        nouns.contains(&"ripple".to_string()),
        "ripple must be in the noun set (older file's NOUN wins)"
    );
    assert!(
        !verbs.contains(&"ripple".to_string()),
        "ripple must NOT be in the verb set (newer file's VERB loses)"
    );
}

// ─── 4. Existing bundled/seed table token cannot be reclassified ─────────────

#[test]
fn table_resident_token_cannot_be_reclassified() {
    // "dog" is already a NOUN in the seed table. A submission tags it VERB.
    // The table-resident classification wins: "dog" is NOT reclassified into
    // the verb set and is NOT duplicated. Asserted here as an explicit
    // no-reclassification conflict case.
    let (_guard, pool_dir, table_path) = setup_fixture("no_reclassify");

    let submission = make_submission(
        &bundled_version(),
        vec![("dog", "VERB"), ("meteor", "NOUN")],
    );
    write_submission(&submission, &pool_dir, "pool_reclassify.json");

    let result = reduce(&pool_dir, &table_path, FIXTURE_NOW, usize::MAX).expect("reduce must not error");

    // Only the genuinely-novel "meteor" expands the table.
    assert_eq!(result.nouns_added, 1, "only meteor added");
    assert_eq!(
        result.verbs_added, 0,
        "dog is table-resident; not reclassified into the verb set"
    );
    assert!(result.skipped >= 1, "dog counted as a skipped (resident) entry");

    let nouns = read_nouns(&table_path);
    let verbs = read_verbs(&table_path);
    // dog stays a NOUN, exactly once, and never becomes a verb.
    assert!(nouns.contains(&"dog".to_string()), "dog remains in the noun set");
    assert!(
        !verbs.contains(&"dog".to_string()),
        "dog must NOT be reclassified into the verb set"
    );
    let dog_count = nouns.iter().filter(|n| n.as_str() == "dog").count();
    assert_eq!(dog_count, 1, "dog appears exactly once — not duplicated");
}

// ─── 5. Stale writable artifact is reseeded before the merge (version gate) ──

/// The stale version every planted artifact carries. `plant_artifact` refuses a
/// stale version equal to the bundled one, so a bundle bump cannot turn these
/// tests into no-ops.
const STALE_VERSION: &str = "0.9.0";

/// A noun that appears in no shipped table. It is planted as a learned token in
/// the stale artifact and must not survive the reseed.
const LEARNED_TOKEN: &str = "zorblaxnoun";

/// A base directory holding `pool/` and, beside it, the writable artifact path:
/// the production layout (`…/lattice/pool` and `…/lattice/WordClassTable.json`).
/// Returns (guard, pool_dir, artifact_path); the guard removes the base directory.
fn setup_beside_pool(label: &str) -> (TempDirGuard, PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!(
        "pool_reducer_beside_{}_{}_{}",
        label,
        std::process::id(),
        nonce()
    ));
    let _ = fs::remove_dir_all(&base);
    let pool_dir = base.join("pool");
    fs::create_dir_all(&pool_dir).expect("create pool dir");
    let artifact = base.join("WordClassTable.json");
    (TempDirGuard(base), pool_dir, artifact)
}

/// Writes a writable artifact at `path`. Its header and verbs come from the
/// bundled table, its nouns are the bundled nouns plus `extra_noun`, and it is
/// stamped with `version`, which must differ from the bundled version.
fn plant_artifact(path: &Path, version: &str, extra_noun: Option<&str>) {
    let bundled: serde_json::Value =
        serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table must parse");
    assert_ne!(version, bundled_version(), "a planted artifact must be stale");
    let mut nouns: Vec<String> = bundled["nouns"]
        .as_array()
        .expect("bundled nouns are an array")
        .iter()
        .map(|v| v.as_str().expect("noun is a string").to_string())
        .collect();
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

/// Reads a JSON file as a generic value, so the test can inspect fields the
/// reducer's private TableArtifact type does not expose.
fn read_json(path: &Path) -> serde_json::Value {
    let data = fs::read(path).expect("read json file");
    serde_json::from_slice(&data).expect("decode json")
}

#[test]
fn lazy_seed_quarantines_stale_artifact_and_merges_into_bundled_copy() {
    // T2. The reducer's lazy seed reconciles the artifact before the merge. The
    // stale artifact moves to pool/quarantine/ with its learned token, a fresh
    // bundled copy takes its place, and the bundled-stamped submission merges
    // into that copy.
    let (_guard, pool_dir, artifact) = setup_beside_pool("lazy_seed");
    plant_artifact(&artifact, STALE_VERSION, Some(LEARNED_TOKEN));
    let sub = make_submission(&bundled_version(), vec![("flimwhistle", "NOUN")]);
    write_submission(&sub, &pool_dir, "pool_lazy_seed.json");

    let result = reduce(&pool_dir, &artifact, FIXTURE_NOW, usize::MAX)
        .expect("reduce must not error");

    assert_eq!(result.consumed, 1, "the bundled-stamped submission is consumed");
    assert_eq!(
        result.quarantined, 0,
        "moving the stale artifact is not counted as a pool quarantine"
    );

    assert_eq!(
        read_json(&artifact)["table_version"],
        bundled_version(),
        "the artifact carries the bundled version after the merge"
    );
    let nouns = read_nouns(&artifact);
    assert!(nouns.contains(&"flimwhistle".to_string()), "the submitted token merges");
    assert!(
        !nouns.contains(&LEARNED_TOKEN.to_string()),
        "the stale artifact's learned token is not carried over"
    );

    let moved = pool_dir.join("quarantine").join("WordClassTable.json");
    assert!(moved.exists(), "the stale artifact is moved to pool/quarantine/");
    assert_eq!(
        read_json(&moved)["table_version"],
        STALE_VERSION,
        "the quarantined copy keeps the stale version"
    );
    assert!(
        read_nouns(&moved).contains(&LEARNED_TOKEN.to_string()),
        "the quarantined copy keeps the learned token"
    );
}

#[test]
fn gate_admits_bundled_version_and_quarantines_stale_submission() {
    // T3. With a stale artifact in place, the gate compares each submission
    // against the bundled version. The bundled-stamped submission is consumed and
    // the stale one is quarantined. The counts alone would also match with the
    // gate reversed, so the file placement and the merged tokens are checked too.
    let (_guard, pool_dir, artifact) = setup_beside_pool("gate");
    plant_artifact(&artifact, STALE_VERSION, None);
    let fresh = make_submission(&bundled_version(), vec![("quorkbeacon", "NOUN")]);
    let stale = make_submission(STALE_VERSION, vec![("stalewidget", "NOUN")]);
    write_submission(&fresh, &pool_dir, "pool_a_fresh.json");
    write_submission(&stale, &pool_dir, "pool_b_stale.json");

    let result = reduce(&pool_dir, &artifact, FIXTURE_NOW, usize::MAX)
        .expect("reduce must not error");

    assert_eq!(result.consumed, 1, "the bundled-stamped submission is consumed");
    assert_eq!(result.quarantined, 1, "the stale submission is quarantined");
    assert!(
        pool_dir.join("archive").join("pool_a_fresh.json").exists(),
        "the consumed submission is archived"
    );
    assert!(
        pool_dir.join("quarantine").join("pool_b_stale.json").exists(),
        "the stale submission sits in quarantine"
    );

    let nouns = read_nouns(&artifact);
    assert!(nouns.contains(&"quorkbeacon".to_string()), "the bundled-stamped token merges");
    assert!(
        !nouns.contains(&"stalewidget".to_string()),
        "the stale submission's token does not merge"
    );
    assert_eq!(read_json(&artifact)["table_version"], bundled_version());
}
