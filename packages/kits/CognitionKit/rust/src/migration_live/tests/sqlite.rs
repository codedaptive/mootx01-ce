// codechi:test rit
//! SQLite-backed end-to-end tests of the production entry point
//! `run_migration_benchmark_sqlite` over a real WAL-mode SQLite estate: the clean run,
//! the C-13 gate, and the disqualified branch the run leaves. The reopen round trip is
//! in `sqlite_reopen.rs`.

use genius_locus_kit::branches::BranchStatus;

use crate::migration_live::run_migration_benchmark_sqlite;
use crate::migration_live::support::{branch_of, origin, plan, TempDb, LOSSY_REASON, NOW};

// These tests cover:
//   - CK-SQLITE-1: a clean run on a scratch estate. It derives, captures,
//     benchmarks, and ranks.
//   - CK-SQLITE-3: dropped concept (empty content). The C-13 gate fires on the
//     SQLite estate, and the production entry point propagates the result.
//   - K1-A: the run leaves a disqualified branch Active and marked.
//
// Isolation: each test mints a unique temp path via `Uuid::new_v4()` and cleans
// up via `TempDb`. No external `tempfile` crate is needed.

// CK-SQLITE-1: the production entry point runs derive, capture, benchmark, and rank
// end to end on a scratch SQLite estate. A clean plan survives the C-13 gate and wins.
#[test]
fn ck_sqlite1_production_entry_runs_end_to_end() {
    let db = TempDb::new("ck1");
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha concept"), ("e2", "beta concept")]);

    let (report, _coord, _handle) =
        run_migration_benchmark_sqlite(db.path(), "test-owner", NOW, &plans, &origin)
            .expect("production entry point must succeed on clean input");

    assert_eq!(
        report.winner.as_deref(),
        Some("flat"),
        "clean plan must win"
    );
    assert!(
        report.disqualified.is_empty(),
        "no dropped concepts ⇒ not disqualified"
    );
    assert_eq!(report.plan_results.len(), 1);
    let pr = &report.plan_results[0];
    assert!(pr.lost.is_empty(), "no concept lost on a clean run");
    assert_eq!(
        pr.recall_overlap, 1.0,
        "every migrated concept is recalled on SQLite"
    );
    assert_eq!(
        pr.mean_reciprocal_rank, 1.0,
        "content-matched queries must place each concept at rank 1 on SQLite (MRR=1.0)"
    );
}

// CK-SQLITE-3: the C-13 zero-silent-loss gate fires on the SQLite production entry
// point. An origin entry with empty content is never captured, so the plan's `lost`
// set is non-empty and C-13 disqualifies it. There is no winner.
#[test]
fn ck_sqlite3_c13_gate_fires_on_sqlite_production_path() {
    let db = TempDb::new("ck3");
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha concept"), ("e3", "")]);

    let (report, _coord, _handle) =
        run_migration_benchmark_sqlite(db.path(), "test-owner", NOW, &plans, &origin)
            .expect("run succeeds even when the plan is disqualified");

    assert!(
        report.winner.is_none(),
        "a lossy plan cannot win; got winner: {:?}",
        report.winner
    );
    assert_eq!(report.disqualified.len(), 1, "one plan must be disqualified");
    assert_eq!(report.disqualified[0].name, "flat");
    assert!(
        report.disqualified[0]
            .lost_concepts
            .contains(&"e3".to_string()),
        "e3 (empty content) must appear in lost_concepts: {:?}",
        report.disqualified[0].lost_concepts
    );
}

// The production SQLite entry point leaves a disqualified branch Active and marked.
// The run does not discard it, so a later confirm can refuse it (C-5).
#[test]
fn ck_k1_a_sqlite_run_retains_disqualified_branch_active_and_marked() {
    let db = TempDb::new("k1a");
    let plans = vec![plan("lossy")];
    let origin = origin(&[("e1", "alpha concept"), ("e3", "")]);

    let (report, coord, _handle) =
        run_migration_benchmark_sqlite(db.path(), "test-owner", NOW, &plans, &origin)
            .expect("run succeeds even when the plan is disqualified");
    assert_eq!(report.disqualified.len(), 1, "one plan must be disqualified");

    let dq_id = branch_of(&report, "lossy");
    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(
        dq.status(),
        BranchStatus::Active,
        "the run must not discard a disqualified branch"
    );
    assert!(dq.is_disqualified(), "the run must mark the disqualified branch");
    assert_eq!(dq.disqualification_reason(), Some(LOSSY_REASON));
}
