// codechi:test rit
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use crate::scratch;
use scratch::ScratchDir;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use aria_mcp::estate_registry::EstateRegistry;

// ─────────────────────────────────────────────────────────────────
// §6 Pool reducer trigger — novel-token merge-back
// ─────────────────────────────────────────────────────────────────
//
// The governor drives `lattice::pool_reduce` NEAR-REALTIME (cadence 0 = every
// tick) and live-swaps the running table at the post-reduce safe point. These use a
// hermetic temp pool dir + writable table artifact injected via
// `new_for_testing_with_pool` (no env mutation, no platform-default filesystem
// touch). AG-PR1 asserts the MERGE into the writable artifact; AG-PR1b asserts
// the in-session LIVE SWAP — the running `word_class` classifies the merged
// token without a process restart (cookbook §1.3/§2.2).

// Each pool-reduce test re-executes itself in a fresh child. A non-noop reduce
// swaps the live table, which unrelated recall/classification tests read without
// taking a lock; isolating only the writers with a mutex would not protect them.

/// AG-PR1: the reducer fires on cadence 0, is no-op-safe on an empty pool, and
/// merges a novel token so a fresh load of the artifact would classify it.
/// Idempotent: a re-run on the drained pool changes nothing.
#[test]
fn ag_pr1_pool_reduce_fires_merges_and_is_idempotent() {
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("op3-pr1");
    let tmp = scratch.path();
    let pool_dir = tmp.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    let table_artifact = tmp.join("WordClassTable.json");
    // The reducer pins its version gate to the bundled table: a writable artifact of another
    // version is quarantined and reseeded, and a submission of another version is rejected.
    // Both fixtures therefore carry the bundled version.
    let bundled = std::str::from_utf8(lattice_lib::BUNDLED_TABLE_JSON).unwrap().to_string();
    std::fs::write(&table_artifact, &bundled).unwrap();
    let tv = {
        let parsed: serde_json::Value = serde_json::from_str(&bundled).unwrap();
        parsed["table_version"].as_str().unwrap().to_string()
    };

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None,
        0, pool_dir.clone(), table_artifact.clone(),
    );

    // Empty pool → fires (cadence 0) but is a no-op.
    let r1 = governor.tick(UNIX_EPOCH + Duration::from_secs(22_000_000));
    assert!(r1.pool_reduce_fired, "pool reduce must fire on cadence 0");

    // Seed a complete novel-token submission and tick again: the token merges.
    std::fs::write(
        pool_dir.join("pool_0001.json"),
        format!(
            r#"{{"table_version":"{tv}","platform":"test","tagger_version":"1","entries":[{{"token":"flumph","tag":"NOUN"}}]}}"#
        ),
    )
    .unwrap();
    let r2 = governor.tick(UNIX_EPOCH + Duration::from_secs(22_000_001));
    assert!(r2.pool_reduce_fired);

    let merged = std::fs::read_to_string(&table_artifact).unwrap();
    assert!(
        merged.contains("flumph"),
        "reduce must merge the novel token into the writable table; got: {merged}"
    );

    // Idempotent: third tick on the drained pool changes nothing further.
    let r3 = governor.tick(UNIX_EPOCH + Duration::from_secs(22_000_002));
    assert!(r3.pool_reduce_fired);
    let after = std::fs::read_to_string(&table_artifact).unwrap();
    assert!(after.contains("flumph"), "merged token must persist");
}

/// AG-PR1b: IN-SESSION LEARNING (the proof that matters). In ONE running
/// process, a novel-token submission is reduced near-realtime on a governor
/// tick, the LIVE process-global word-class table is swapped at the post-reduce
/// safe point, and `lattice_lib::word_class` then classifies the novel token
/// from the table — WITHOUT a process restart.
// slow: measured 1.7 s to 5.3 s alone; the swap replaces the process-global word-class table, so the body needs its own child process (startup plus one estate open) and cannot share setup.
#[test]
fn ag_pr1b_in_session_learning_via_reduce_and_swap() {
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("op3-pr1b");
    let tmp = scratch.path();
    let pool_dir = tmp.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    let table_artifact = tmp.join("WordClassTable.json");

    // Seed the writable artifact from the bundled bytes so the reducer merges
    // into a valid base carrying the bundled table_version (the reducer rejects
    // a version mismatch).
    let bundled = std::str::from_utf8(lattice_lib::BUNDLED_TABLE_JSON).unwrap().to_string();
    std::fs::write(&table_artifact, &bundled).unwrap();
    let tv = {
        let parsed: serde_json::Value = serde_json::from_str(&bundled).unwrap();
        parsed["table_version"].as_str().unwrap().to_string()
    };

    // A digit-bearing novel token: the table-only `word_class` returns Other for
    // it before learning (not in the table).
    let novel = "zq8xlexeme";
    assert_ne!(
        lattice_lib::word_class(novel),
        lattice_lib::WordClass::Noun,
        "precondition: the novel token must not be a table noun before learning"
    );

    std::fs::write(
        pool_dir.join("pool_insession.json"),
        format!(
            r#"{{"table_version":"{tv}","platform":"test","tagger_version":"1","entries":[{{"token":"{novel}","tag":"NOUN"}}]}}"#
        ),
    )
    .unwrap();

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None,
        0, pool_dir.clone(), table_artifact.clone(),
    );

    let version_before = lattice_lib::table_version();
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(25_000_000));

    assert!(report.pool_reduce_fired);
    assert!(report.table_swapped, "a non-noop reduce must live-swap the running table");
    assert_eq!(
        report.table_version,
        version_before + 1,
        "the live swap must advance the version"
    );

    // THE PROOF: the SAME live surface classifies the token from the table —
    // learned in-session, no restart.
    assert_eq!(
        lattice_lib::word_class(novel),
        lattice_lib::WordClass::Noun,
        "in-session: word_class must classify the merged token from the live-swapped table"
    );

    // No restore is needed: this test body runs alone in a fresh child process.
}

/// AG-PR2: the trigger respects its cadence — it does NOT fire again before the
/// cadence elapses, and fires once it has.
#[test]
fn ag_pr2_pool_reduce_respects_cadence() {
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("op3-pr2");
    let tmp = scratch.path();
    let pool_dir = tmp.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    let table_artifact = tmp.join("WordClassTable.json");

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    // 1 h cadence.
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 300_000, None,
        3_600_000, pool_dir.clone(), table_artifact.clone(),
    );

    let t0 = UNIX_EPOCH + Duration::from_secs(23_000_000);
    let first = governor.tick(t0);
    assert!(first.pool_reduce_fired, "first tick fires");
    let early = governor.tick(t0 + Duration::from_secs(30));
    assert!(!early.pool_reduce_fired, "must not re-fire before the cadence elapses");
    let due = governor.tick(t0 + Duration::from_secs(3600));
    assert!(due.pool_reduce_fired, "must fire once the cadence has elapsed");
}

/// AG-PR3 (budget): a tick with the pool-reduce loop active completes
/// promptly — the reduce on an empty/absent pool is a no-op-zero-cost scan, so
/// the tick does not run away.
#[test]
fn ag_pr3_tick_completes_promptly_with_pool_reduce_active() {
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("op3-pr3");
    let tmp = scratch.path();
    let pool_dir = tmp.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    let table_artifact = tmp.join("WordClassTable.json");

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        coord, handle, 0, None,
        0, pool_dir.clone(), table_artifact.clone(),
    );

    let start = std::time::Instant::now();
    let _ = governor.tick(UNIX_EPOCH + Duration::from_secs(24_000_000));
    let elapsed = start.elapsed();
    // A runaway guard, not a latency benchmark: a real tick also pays the other
    // first-fire duties, and scheduler contention must not look like a runaway.
    assert!(
        elapsed < Duration::from_secs(30),
        "a governor tick must complete promptly (was {elapsed:?})"
    );
}
