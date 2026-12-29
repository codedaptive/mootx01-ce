// codechi:test zit
// index_read_tests.rs: index-state reads and lifecycle filters.

use crate::error::CorpusKitResult;
use crate::index_state_store::CorpusIndexStateStore;
use std::collections::HashSet;
use std::sync::Arc;
use super::fixtures::{fixture, id_set, ids, in_caller_block, index_fixtures, local_estate};
use super::test_constants::{INDEX, SENTINEL};

/// Index-state reads through the caller's handle match the public reads. The statement
/// counter moves by one per single read and by one per chunk of distinct IDs, with the chunk
/// boundary at 900. Each count is one COUNT statement with no row read, and the public single
/// and batch reads are each counted once.
#[test]
fn index_reads_and_instrumentation_use_caller_rows() {
    let (storage, tap) = local_estate(&index_fixtures());
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));
    let public_all = index.all_states().expect("public all");
    let public_active = index.active_indexed_states().expect("public active");
    let batch_ids = ids(&["active-a", "removed-d", "missing", "active-a"]);
    let public_batch = index.states_for(&batch_ids).expect("public batch");
    let public_excluding = index.count_excluding(SENTINEL).expect("public count");

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        assert_eq!(
            index.state_from("active-a", rows)?,
            Some(fixture("active-a")),
            "one state by ID"
        );
        assert_eq!(index.state_from("missing", rows)?, None, "an absent ID");
        let all = index.all_states_from(rows)?;
        assert_eq!(all, public_all, "every state matches the public read");
        assert_eq!(all.len(), 8, "every fixture, ascending by content ID");
        assert_eq!(index.active_indexed_states_from(rows)?, public_active, "active states");
        let batch = index.states_for_from(&batch_ids, rows)?;
        assert_eq!(batch, public_batch, "the batch matches the public batch");
        assert_eq!(
            batch.keys().cloned().collect::<HashSet<_>>(),
            id_set(&["active-a", "removed-d"]),
            "the batch dedupes and omits absent IDs"
        );

        tap.clear_events();
        assert_eq!(index.active_indexed_count_from(rows)?, 2, "active count");
        assert_eq!(index.count_excluding_from(SENTINEL, rows)?, 7, "rows other than the sentinel");
        assert_eq!(index.count_excluding_from(SENTINEL, rows)?, public_excluding, "public agrees");
        assert_eq!(
            tap.events(),
            vec![format!("count {INDEX}"); 3],
            "each count is one COUNT statement and no row read"
        );

        let mut previous = index.state_read_statements();
        index.state_from("active-a", rows)?;
        assert_eq!(index.state_read_statements() - previous, 1, "one single read, one statement");
        previous = index.state_read_statements();
        for (size, statements) in [(899_usize, 1_u64), (900, 1), (901, 2)] {
            let bulk: Vec<String> = (0..size).map(|n| format!("bulk-{n}")).collect();
            index.states_for_from(&bulk, rows)?;
            assert_eq!(
                index.state_read_statements() - previous,
                statements,
                "{size} distinct IDs cost {statements} statement(s)"
            );
            previous = index.state_read_statements();
        }
        let mut duplicated: Vec<String> = (0..900).map(|n| format!("bulk-{n}")).collect();
        duplicated.extend(ids(&["bulk-0", "bulk-1", "bulk-2", "bulk-3", "bulk-4"]));
        index.states_for_from(&duplicated, rows)?;
        assert_eq!(
            index.state_read_statements() - previous,
            1,
            "duplicates collapse to 900 distinct IDs, one statement"
        );
        Ok(())
    })
    .expect("index read block");

    let previous = index.state_read_statements();
    index.state("active-a").expect("public single read");
    assert_eq!(
        index.state_read_statements() - previous,
        1,
        "the public single read is counted once, not in both the wrapper and the helper"
    );
    let previous = index.state_read_statements();
    let bulk: Vec<String> = (0..901).map(|n| format!("bulk-{n}")).collect();
    index.states_for(&bulk).expect("public bulk read");
    assert_eq!(
        index.state_read_statements() - previous,
        2,
        "the public batch is counted once per chunk"
    );
}

/// The active, removed and shared-retained filters agree between the caller's handle and the
/// public defaults over every fixture lifecycle, and a stray bit 16 without the removed bit
/// is neither removed nor retained.
#[test]
fn active_removed_retained_filters_match_public_defaults() {
    let (storage, tap) = local_estate(&index_fixtures());
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));
    let candidates = id_set(&[
        "active-a",
        "active-b",
        "pending-c",
        "removed-d",
        "removed-lexical-f",
        "retained-e",
        "stray-16",
        SENTINEL,
        "ghost",
    ]);
    let public_active = index.active_indexed_content_ids(&candidates).expect("active");
    let public_count = index.active_indexed_count().expect("count");
    let public_removed = index.removed_content_ids(&candidates).expect("removed");
    let public_retained = index.shared_rows_retained_content_ids().expect("retained");

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        let active = index.active_indexed_content_ids_from(&candidates, rows)?;
        assert_eq!(active, id_set(&["active-a", "active-b"]), "the active set");
        assert_eq!(active, public_active, "active matches the public default");
        let count = index.active_indexed_count_from(rows)?;
        assert_eq!(count, 2, "active count");
        assert_eq!(count, public_count, "active count matches the public default");
        assert_eq!(
            index.active_indexed_states_from(rows)?,
            vec![fixture("active-a"), fixture("active-b")],
            "active states"
        );
        let removed = index.removed_content_ids_from(&candidates, rows)?;
        assert_eq!(
            removed,
            id_set(&["removed-d", "removed-lexical-f", "retained-e"]),
            "every tombstone, lexically indexed or not; a stray bit 16 is not removed"
        );
        assert_eq!(removed, public_removed, "removed matches the public default");
        let retained = index.shared_rows_retained_content_ids_from(rows)?;
        assert_eq!(retained, ids(&["retained-e"]), "a stray bit 16 is not an owed tombstone");
        assert_eq!(retained, public_retained, "retained matches the public default");
        Ok(())
    })
    .expect("filter block");
}
