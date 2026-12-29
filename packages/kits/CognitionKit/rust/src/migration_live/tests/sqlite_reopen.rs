// codechi:test rit
//! CK-SQLITE-2: rows written by `run_migration_benchmark_sqlite` decode after the
//! SQLite store is closed and reopened. The test is one long case, kept whole.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

use crate::migration_live::support::{all_frame, origin, plan, TempDb, NOW};
use crate::migration_live::{confirm_migration_promotion, run_migration_benchmark_sqlite};

// CK-SQLITE-2: primitive decode across a reopen. The benchmark runs, then the store
// is dropped and reopened on the same file under a fresh coordinator. Rows written
// by `capture` must decode on read back. drawer.id is stored as UUID TEXT and
// adjective_bitmap as INTEGER. `string_value_of` accepts both `TypedValue::Uuid` and
// `TypedValue::Text`, and `i64_value_of` accepts `TypedValue::Int`, `Bitmap`, and
// `Timestamp`. If decode breaks, recall returns an empty vec and the count assertion fails.
//
// Two recall passes check different parts of the decode chain:
//   - Structured (HydrationLevel::Structured): id decode. Each drawer must have a
//     non-empty id (uuid column: TypedValue::Uuid or Text(uuid-str)).
//   - Full (HydrationLevel::Full): content decode. Structured recall omits content
//     (no-blob lane, LOCUSKIT_SPEC § 5 B-12) and returns "". Only the full path
//     reads the content column from disk.
#[test]
fn ck_sqlite2_rows_survive_close_reopen_decode_trap_clean() {
    let db = TempDb::new("ck2");
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha concept"), ("e2", "beta concept")]);

    // Captures land in the derived branch.
    let (_report, mut coord, handle) =
        run_migration_benchmark_sqlite(db.path(), "test-owner", NOW, &plans, &origin)
            .expect("first run");

    // Promote the winner so the migrated rows reach the parent estate. Rows left on
    // the branch stay isolated in the COW estate and do not appear in a fresh store
    // open. Promotion copies them via `neuron_kit::branch_ops::promote_branch`.
    let winner_plan = _report.winner.as_deref().expect("winner");
    confirm_migration_promotion(&mut coord, &_report, winner_plan, &handle, NOW)
        .expect("promotion");

    assert_eq!(
        coord.recall(&handle, all_frame(), NOW).unwrap().len(),
        2,
        "two migrated rows must be in the parent before reopen"
    );

    // Drop the coordinator, which holds all in-process state, and reopen the same
    // file. This forces a cold read from the WAL-mode database through the TypedValue
    // decode path. UUID columns decode to TypedValue::Uuid when the schema hints the
    // type, and to TypedValue::Text otherwise. Either way `string_value_of` must
    // return the original id string.
    drop(coord);
    let store2 =
        locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(db.path(), NOW, None, 5.0)
            .expect("reopen store");
    let store2_arc: Arc<dyn DrawerStore> = Arc::new(store2);
    let mut coord2 = EstateCoordinator::new();
    let h2 = coord2
        .open(store2_arc, OwnerCredentials::new("test-owner"), 0, i64::MAX)
        .expect("reopen coordinator");

    // Pass 1: structured recall checks the row count and id decode. Structured recall
    // projects every column except content (no-blob lane). Zero rows means the read
    // path failed on a primitive type.
    let recalled_structured = coord2
        .recall(&h2, all_frame(), NOW)
        .expect("structured recall after reopen");
    assert_eq!(
        recalled_structured.len(),
        2,
        "both rows must be recalled from the reopened SQLite estate (structured); \
         zero means the primitive-decode trap fired on the id/bitmap columns"
    );
    for d in &recalled_structured {
        assert!(
            !d.id.is_empty(),
            "drawer.id must not be empty after SQLite reopen decode (structured)"
        );
    }

    // Pass 2: full recall checks content decode. HydrationLevel::Full reads the
    // content blob from disk, and undecoded content would come back empty.
    let mut full_frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    full_frame.hydration_level = HydrationLevel::Full;
    full_frame.ordering = Ordering::ByEventTimeDesc;
    let recalled_full = coord2
        .recall(&h2, full_frame, NOW)
        .expect("full recall after reopen");
    assert_eq!(
        recalled_full.len(),
        2,
        "both rows must be recalled from the reopened SQLite estate (full)"
    );
    let contents: Vec<String> = recalled_full.iter().map(|d| d.content.clone()).collect();
    assert!(
        contents.iter().any(|c| c.contains("alpha")),
        "alpha content must survive reopen and full decode: {:?}",
        contents
    );
    assert!(
        contents.iter().any(|c| c.contains("beta")),
        "beta content must survive reopen and full decode: {:?}",
        contents
    );
}
