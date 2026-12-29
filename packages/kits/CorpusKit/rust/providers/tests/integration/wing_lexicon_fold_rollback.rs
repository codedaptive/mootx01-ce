//! A failed change restores the pairs it started from, over documents large
//! enough to reach the fold work limit.
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use persistence_kit::{IsolationLevel, StorageError, StorageTransaction};

use crate::support::{change, checkpoint, counts, doc, fold, prepared};

#[test]
fn a_failed_change_restores_its_starting_pairs_exactly() {
    let original = doc("source-a", 1, "anchor apple bright");
    let mut inconsistent = original.clone();
    inconsistent.text = "anchor apple bright missing".into();
    let revised = doc("source-a", 2, "revised source text");
    let oversized = doc("source-a", 2, &"orchard apricot ".repeat(65_000));

    for (previous, current, reason) in [
        (&inconsistent, &revised, "revisedSource"),
        (&original, &oversized, "workLimit"),
    ] {
        let (storage, store) = prepared();
        fold(&storage, &store, &[change(None, &original)]);
        let before = checkpoint(&storage);
        assert!(!before.pairs.is_empty());
        fold(&storage, &store, &[change(Some(previous), current)]);
        let after = checkpoint(&storage);
        assert_eq!(after.pairs, before.pairs, "{reason} must restore all starting pairs");
        assert_eq!(after.reason.as_deref(), Some(reason));
    }

    let (storage, store) = prepared();
    let source_b = doc("source-b", 1, "anchor apple");
    let source_a = doc("source-a", 1, "bright cherry");
    fold(&storage, &store, &[change(None, &source_b), change(None, &source_a)]);
    let mut before = checkpoint(&storage);
    *before.pairs.get_mut("anchor").unwrap().get_mut("apple").unwrap() = u64::MAX;
    let mut row = counts(&storage);
    row.counts = serde_json::to_vec(&before).unwrap();
    storage.transaction(IsolationLevel::Serializable, &mut |tx: &dyn StorageTransaction| {
        CorpusProviderCountsStore::new(storage.clone()).upsert_into(&row, &tx.row_store())
            .map_err(|error| StorageError::BackendError { underlying: error.to_string() })
    }).unwrap();
    assert_eq!(checkpoint(&storage).pairs, before.pairs);

    let revised_a = doc("source-a", 2, "anchor apple");
    fold(&storage, &store, &[change(Some(&source_a), &revised_a)]);
    let after = checkpoint(&storage);
    assert_eq!(after.pairs, before.pairs, "overflow must restore earlier subtract writes");
    assert_eq!(after.reason.as_deref(), Some("workLimit"));
    assert_eq!(counts(&storage).document_count, 2);
}
