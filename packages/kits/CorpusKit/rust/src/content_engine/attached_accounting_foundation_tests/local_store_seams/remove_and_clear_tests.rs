// codechi:test rit
// remove_and_clear_tests.rs: index-state soft remove and the retained and whole clears.

use crate::error::CorpusKitResult;
use crate::index_state_operational::{
    soft_removed_bitmap, INDEX_BIT_HAS_DENSE_TEXT, INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED,
    INDEX_BIT_SHARED_ROWS_RETAINED,
};
use crate::index_state_store::CorpusIndexStateStore;
use persistence_kit::TypedValue;
use std::sync::Arc;
use super::fixtures::{bitmap_from, ids, in_caller_block, ix_state, local_estate};
use super::test_constants::{COVERAGE_AND_GENERATION, COVERED_SLOT_ZERO, INDEX, LATER_MILLIS};

/// A soft remove keeps the applied cursor and stamps the caller's instant. An absent ID is a
/// no-op, the shared-rows-retained flag adds bit 16 only, and a row written only inside the
/// block keeps its cursor.
#[test]
fn soft_remove_keeps_cursor_and_caller_instant() {
    let mut kept = ix_state(
        "s1",
        INDEX_BIT_LEXICALLY_INDEXED | INDEX_BIT_HAS_DENSE_TEXT | COVERED_SLOT_ZERO | (3 << 12),
    );
    kept.revision = 7;
    kept.applied_cursor = Some("cursor-9".to_string());
    let (storage, tap) =
        local_estate(&[kept, ix_state("s2", INDEX_BIT_LEXICALLY_INDEXED)]);
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        index.soft_remove_into("s1", LATER_MILLIS, false, rows)?;
        let removed = index.state_from("s1", rows)?.expect("the tombstone stays");
        assert_eq!(removed.revision, 0, "revision reset");
        assert_eq!(removed.digest, "", "digest reset");
        assert_eq!(removed.index_version, 0, "index version reset");
        assert_eq!(removed.applied_cursor, Some("cursor-9".to_string()), "the cursor survives");
        assert_eq!(removed.updated_at_millis, LATER_MILLIS, "the caller's instant");
        assert_eq!(removed.operational_bitmap, INDEX_BIT_REMOVED, "every other bit cleared");

        index.soft_remove_into("nope", LATER_MILLIS, false, rows)?;
        assert_eq!(index.state_from("nope", rows)?, None, "an absent ID stays absent");

        index.soft_remove_into("s2", LATER_MILLIS, true, rows)?;
        let retained = index.state_from("s2", rows)?.expect("the tombstone stays");
        assert_eq!(
            retained.operational_bitmap,
            INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED,
            "the retained flag adds bit 16 only"
        );
        assert_eq!(retained.applied_cursor, None, "no cursor to keep");

        // A row only the block has written: its cursor is read through the block's rows.
        let mut uncommitted = ix_state("s3", INDEX_BIT_LEXICALLY_INDEXED);
        uncommitted.applied_cursor = Some("cursor-11".to_string());
        index.advance_into(&uncommitted, rows)?;
        index.soft_remove_into("s3", LATER_MILLIS, false, rows)?;
        assert_eq!(
            index.state_from("s3", rows)?.and_then(|state| state.applied_cursor),
            Some("cursor-11".to_string()),
            "the cursor of an uncommitted row survives"
        );
        Ok(())
    })
    .expect("soft remove block");

    let published = index.state("s1").expect("read").expect("committed tombstone");
    assert_eq!(published.operational_bitmap, soft_removed_bitmap(false), "committed bitmap");
    assert_eq!(published.applied_cursor, Some("cursor-9".to_string()), "committed cursor");
}

/// The shared-rows-retained clear removes bit 16 and nothing else, with one update per
/// distinct named ID that holds bit 16. A malformed bitmap on a read is skipped, so that row
/// keeps bit 16. The clear selects on bit 16 alone, so a stray bit 16 is cleared too.
#[test]
fn shared_retained_clear_preserves_other_bits() {
    let (storage, tap) = local_estate(&[
        ix_state(
            "r1",
            INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED | COVERAGE_AND_GENERATION,
        ),
        ix_state(
            "r2",
            INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED | INDEX_BIT_HAS_DENSE_TEXT,
        ),
        ix_state("n1", INDEX_BIT_REMOVED),
        ix_state("m1", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
        ix_state("stray-16", INDEX_BIT_SHARED_ROWS_RETAINED),
    ]);
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));
    let update = format!("update {INDEX}");

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        tap.clear_events();
        index.clear_shared_rows_retained_into(&ids(&["r1", "r1", "r2", "n1", "missing"]), rows)?;
        assert_eq!(tap.count(&update), 2, "one update per distinct ID still holding bit 16");
        assert_eq!(
            bitmap_from(&index, "r1", rows)?,
            Some(INDEX_BIT_REMOVED | COVERAGE_AND_GENERATION),
            "only bit 16 is cleared"
        );
        assert_eq!(
            bitmap_from(&index, "r2", rows)?,
            Some(INDEX_BIT_REMOVED | INDEX_BIT_HAS_DENSE_TEXT),
            "the dense bit stays"
        );
        assert_eq!(bitmap_from(&index, "n1", rows)?, Some(INDEX_BIT_REMOVED), "untouched");
        assert_eq!(index.state_from("missing", rows)?, None, "no row is created");

        tap.clear_events();
        tap.return_value(Some((INDEX, "operational_bitmap", TypedValue::Null)));
        index.clear_shared_rows_retained_into(&ids(&["m1"]), rows)?;
        tap.return_value(None);
        assert_eq!(tap.count(&update), 0, "a malformed bitmap is skipped");
        assert_eq!(
            bitmap_from(&index, "m1", rows)?,
            Some(INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
            "the skipped row keeps bit 16"
        );

        tap.clear_events();
        index.clear_shared_rows_retained_into(&ids(&["stray-16"]), rows)?;
        assert_eq!(tap.count(&update), 1, "the clear selects on bit 16 alone");
        assert_eq!(bitmap_from(&index, "stray-16", rows)?, Some(0), "the stray bit 16 is cleared");
        Ok(())
    })
    .expect("retained clear block");

    assert_eq!(
        index.shared_rows_retained_content_ids(),
        Ok(ids(&["m1"])),
        "only the skipped tombstone is still owed"
    );
    assert_eq!(index.all_states().map(|states| states.len()), Ok(5), "no row is removed");
}

/// The whole clear and the retained clear are distinct. The except-retained clear keeps only
/// rows that are removed AND hold bit 16. The whole clear deletes everything, and an
/// ID-scoped clear touches no other ID.
#[test]
fn wholesale_and_retained_clears_remain_distinct() {
    let states = vec![
        ix_state("w1", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
        ix_state("w2", INDEX_BIT_REMOVED),
        ix_state("w3", INDEX_BIT_LEXICALLY_INDEXED),
        ix_state("stray-16", INDEX_BIT_SHARED_ROWS_RETAINED),
        ix_state("other", INDEX_BIT_LEXICALLY_INDEXED),
    ];
    let (storage, tap) = local_estate(&states);
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        index.clear_all_except_retained_tombstones_into(rows)?;
        let survivors: Vec<String> =
            index.all_states_from(rows)?.into_iter().map(|state| state.content_id).collect();
        assert_eq!(
            survivors,
            ids(&["w1"]),
            "only a removed row holding bit 16 survives; the stray bit 16 is deleted"
        );
        assert_eq!(
            bitmap_from(&index, "w1", rows)?,
            Some(INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
            "the survivor is untouched"
        );

        for state in &states[1..] {
            index.advance_into(state, rows)?;
        }
        index.clear_into("w3", rows)?;
        assert_eq!(index.state_from("w3", rows)?, None, "the named row is deleted");
        assert!(index.state_from("other", rows)?.is_some(), "another ID is kept");
        assert!(index.state_from("w1", rows)?.is_some(), "the tombstone is kept");

        index.clear_all_into(rows)?;
        assert_eq!(index.all_states_from(rows)?, Vec::new(), "the whole clear deletes every row");
        Ok(())
    })
    .expect("clear block");
    assert_eq!(index.shared_rows_retained_content_ids(), Ok(Vec::new()), "nothing is owed");
}
