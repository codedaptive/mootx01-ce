// codechi:test zit
use super::*;

// T6: removal under a foreign claim sets the shared-rows bit on the tombstone.
#[test]
fn removal_under_a_foreign_claim_sets_the_shared_rows_bit() {
    let (_engine, storage) = tombstoned_fixture(true);
    let state = state_of(&storage, "a").expect("a keeps its tombstone");
    assert!(state.is_removed(), "a is not tombstoned");
    assert_ne!(
        state.operational_bitmap & SHARED_ROWS_RETAINED_BIT,
        0,
        "bit 16 not set on the tombstone of a: bitmap {:#x}",
        state.operational_bitmap
    );
    assert!(
        state.is_shared_rows_retained(),
        "is_shared_rows_retained() disagrees with bit 16"
    );
    assert_eq!(shared_rows_retained_ids(&storage), vec!["a".to_string()]);
}

// T6 (GUARD): removal with no foreign claim leaves the shared-rows bit clear.
#[test]
fn removal_without_a_foreign_claim_leaves_the_shared_rows_bit_clear() {
    let (_engine, storage) = tombstoned_fixture(false);
    let state = state_of(&storage, "a").expect("a keeps its tombstone");
    assert!(state.is_removed(), "a is not tombstoned");
    assert_eq!(
        state.operational_bitmap & SHARED_ROWS_RETAINED_BIT,
        0,
        "bit 16 set with no foreign claim: bitmap {:#x}",
        state.operational_bitmap
    );
    assert!(!state.is_shared_rows_retained());
    assert!(shared_rows_retained_ids(&storage).is_empty());
}

// T7a: while the foreign claim holds, the release sweep keeps a's rows and the bit.
#[test]
fn release_sweep_keeps_rows_while_the_foreign_claim_holds() {
    let (engine, storage) = tombstoned_fixture(true);
    engine
        .reconcile_configured_providers(NOW)
        .expect("reconcile");
    for model in SIGNALS {
        for lane in LANES {
            assert!(
                vector_items(&storage, model, lane).contains("a"),
                "sweep deleted a's row in {model} lane {lane} while the claim held"
            );
        }
    }
    let state = state_of(&storage, "a").expect("a keeps its tombstone");
    assert_ne!(
        state.operational_bitmap & SHARED_ROWS_RETAINED_BIT,
        0,
        "bit 16 not set on a's tombstone while the foreign claim still holds: bitmap {:#x}",
        state.operational_bitmap
    );
    assert_eq!(
        shared_rows_retained_ids(&storage),
        vec!["a".to_string()],
        "the sweep queue dropped a while the foreign claim still holds"
    );
}

// T7b: after the last claim is released, the next reconcile deletes a's rows,
// clears the bit, keeps the removed bit, and leaves the live id's rows intact.
#[test]
fn release_sweep_deletes_a_tombstones_rows_after_the_last_claim_is_released() {
    let (engine, storage) = tombstoned_fixture(true);
    release_foreign(&storage);
    engine
        .reconcile_configured_providers(NOW)
        .expect("reconcile");
    assert_eq!(
        vector_rows_for_item(&storage, "a"),
        0,
        "a's vector rows survived the release sweep"
    );
    let state = state_of(&storage, "a").expect("a keeps its tombstone");
    assert!(state.is_removed(), "a lost its removed bit");
    assert_eq!(
        state.operational_bitmap & SHARED_ROWS_RETAINED_BIT,
        0,
        "bit 16 survived the release sweep: bitmap {:#x}",
        state.operational_bitmap
    );
    assert!(!state.is_shared_rows_retained());
    assert!(
        shared_rows_retained_ids(&storage).is_empty(),
        "the sweep left a in the shared-rows-retained queue"
    );
    for model in SIGNALS {
        for lane in LANES {
            assert!(
                vector_items(&storage, model, lane).contains("b"),
                "live b lost its row in {model} lane {lane}"
            );
        }
    }
}

// T8: destroy keeps the retained tombstone and drops live state rows.
#[test]
fn destroy_recall_index_keeps_a_retained_tombstone() {
    let (engine, storage) = tombstoned_fixture(true);
    engine.destroy_recall_index().expect("destroy recall index");
    let state = state_of(&storage, "a").expect("a's tombstone was wiped by destroy");
    assert!(state.is_removed(), "a lost its removed bit on destroy");
    assert_ne!(
        state.operational_bitmap & SHARED_ROWS_RETAINED_BIT,
        0,
        "bit 16 lost on destroy: bitmap {:#x}",
        state.operational_bitmap
    );
    assert_eq!(
        shared_rows_retained_ids(&storage),
        vec!["a".to_string()],
        "destroy dropped a from the shared-rows-retained queue"
    );
    assert!(
        state_of(&storage, "b").is_none(),
        "live b kept its state row through destroy"
    );
}
