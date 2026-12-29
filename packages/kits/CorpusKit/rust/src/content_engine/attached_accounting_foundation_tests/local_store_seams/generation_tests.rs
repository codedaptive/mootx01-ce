// codechi:test rit
// generation_tests.rs: the basis generation counter and its sweep.

use crate::error::CorpusKitResult;
use crate::index_state_operational::{
    INDEX_BIT_HAS_DENSE_TEXT, INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED,
    INDEX_BIT_SHARED_ROWS_RETAINED,
};
use crate::index_state_store::CorpusIndexStateStore;
use persistence_kit::TypedValue;
use std::sync::Arc;
use super::super::test_constants::NOW_MILLIS;
use super::fixtures::{bitmap_from, in_caller_block, ix_state, local_estate};
use super::test_constants::{GENERATION, GENERATION_FIVE};

/// The basis generation wraps from 15 to 0 through the caller's handle, a missing or
/// malformed counter reads as 0, and the sweep after three more increments resets the
/// counter and clears only the coverage and generation bits while the lifecycle bits, the
/// retained bit, the revision, the digest and the instant stay.
#[test]
fn generation_wrap_and_sweep_use_same_rows() {
    let (storage, tap) = local_estate(&[
        ix_state(
            "g1",
            INDEX_BIT_LEXICALLY_INDEXED | (1 << 5) | (1 << 4) | GENERATION_FIVE,
        ),
        ix_state(
            "g2",
            INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED | (1 << 6) | (2 << 12),
        ),
        ix_state("g3", INDEX_BIT_LEXICALLY_INDEXED | INDEX_BIT_HAS_DENSE_TEXT),
    ]);
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));

    in_caller_block(&storage, &tap, |rows| -> CorpusKitResult<()> {
        assert_eq!(index.basis_generation_from(rows)?, 0, "a missing counter reads as zero");
        let mut stamps = Vec::new();
        for _ in 0..16 {
            stamps.push(index.increment_basis_generation_into(rows)?);
        }
        assert_eq!(
            stamps,
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0],
            "increments return the new value, wrapping at 16"
        );
        assert_eq!(index.basis_generation_from(rows)?, 0, "the counter wrapped");
        tap.return_value(Some((
            GENERATION,
            "basis_generation",
            TypedValue::Text("x".to_string()),
        )));
        let unreadable = index.basis_generation_from(rows);
        tap.return_value(None);
        assert_eq!(unreadable, Ok(0), "a malformed counter reads as zero");

        for _ in 0..3 {
            index.increment_basis_generation_into(rows)?;
        }
        assert_eq!(index.basis_generation_from(rows)?, 3, "three more increments");
        index.reset_generation_sweep_into(rows)?;
        assert_eq!(index.basis_generation_from(rows)?, 0, "the sweep zeroes the counter");

        let g1 = index.state_from("g1", rows)?.expect("g1");
        assert_eq!(g1.operational_bitmap, INDEX_BIT_LEXICALLY_INDEXED, "coverage and stamp cleared");
        assert_eq!(g1.revision, 3, "revision kept");
        assert_eq!(g1.digest, "digest-g1", "digest kept");
        assert_eq!(g1.updated_at_millis, NOW_MILLIS, "instant kept");
        assert_eq!(
            bitmap_from(&index, "g2", rows)?,
            Some(INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
            "a tombstone keeps its removed and retained bits"
        );
        assert_eq!(
            bitmap_from(&index, "g3", rows)?,
            Some(INDEX_BIT_LEXICALLY_INDEXED | INDEX_BIT_HAS_DENSE_TEXT),
            "a row with no coverage is unchanged"
        );
        Ok(())
    })
    .expect("generation block");
    assert_eq!(index.basis_generation(), Ok(0), "the sweep's counter is committed");
    tap.return_value(Some((GENERATION, "basis_generation", TypedValue::Text("x".to_string()))));
    assert_eq!(index.basis_generation(), Ok(0), "a malformed counter reads as zero publicly");
    tap.return_value(None);
}
