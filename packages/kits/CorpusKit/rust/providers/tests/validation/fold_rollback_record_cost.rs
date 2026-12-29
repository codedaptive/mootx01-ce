//! Validation: the rollback-record pair entries one fold holds per change stay
//! flat as a wing's stored state grows (GROUP=validation). It reads the
//! `test-seams` counter `WingLexiconStore::fold_pair_entries_on_this_thread`,
//! so the program builds only with that feature.
use std::sync::Arc;

use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use persistence_kit::Storage;

#[path = "../support/wing_lexicon_fold.rs"]
mod support;
use support::{change, checkpoint, counts, doc, fold, prepared};

// Counts rollback-record entries per change; fold_allocation_cost catches whole-state copies.
#[test]
fn fold_rollback_record_per_change_stays_flat_as_stored_state_grows() {
    let (small_storage, small_store) = prepared();
    let (large_storage, large_store) = prepared();
    let old = doc("revised", 1, "oldterm sharedterm oldcontext");
    let new = doc("revised", 2, "newterm sharedterm newcontext");
    let fresh = doc("fresh", 1, "freshterm freshcontext sharedterm");

    for (storage, store, size) in [(&small_storage, &small_store, 1), (&large_storage, &large_store, 210)] {
        let mut seed = vec![change(None, &old)];
        seed.extend((0..size).map(|i| {
            let id = format!("seed-{i}");
            change(None, &doc(&id, 1, &format!("seedalpha{i} seedbeta{i} seedgamma{i}")))
        }));
        fold(storage, store, &seed);
    }
    assert!(counts(&small_storage).vocab_size < 20);
    assert!(counts(&large_storage).vocab_size >= 500);

    let batch = [change(None, &fresh), change(Some(&old), &new)];
    let measure = |storage: &Arc<dyn Storage>, store: &WingLexiconStore| {
        let before = WingLexiconStore::fold_pair_entries_on_this_thread();
        fold(storage, store, &batch);
        let delta = WingLexiconStore::fold_pair_entries_on_this_thread() - before;
        let state = checkpoint(storage);
        assert_eq!(state.reason.as_deref(), Some("sourceMutation"));
        assert!(!state.pairs.contains_key("oldterm"));
        assert!(state.pairs.contains_key("newterm"));
        assert!(state.pairs.contains_key("freshterm"));
        delta
    };
    let small_delta = measure(&small_storage, &small_store);
    let large_delta = measure(&large_storage, &large_store);
    assert!(small_delta > 0);
    assert_eq!(small_delta, large_delta, "rollback work must depend on the changes, not stored state");
}
