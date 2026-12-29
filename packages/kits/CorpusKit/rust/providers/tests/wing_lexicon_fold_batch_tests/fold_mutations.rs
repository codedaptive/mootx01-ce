// codechi:test rit
//! Admission masking, rollback with the transaction, and one counts decode per batch.

use persistence_kit::IsolationLevel;

use corpus_kit_providers::wing_lexicon_store::{WingLexiconChange, WingLexiconDocument, WingLexiconStore};

use super::support::*;

/// State bits above the low six do not affect admission (the state is the low
/// six bits), in both ports.
#[test]
fn high_state_bits_are_masked_for_admission() {
    let (storage, store) = prepared(memory());
    let doc = WingLexiconDocument { id: "high-bits".into(), revision: 1, digest: "high-bits-digest".into(),
        text: "anchor apple bright".into(), raw_state: 0x40 | 2, raw_sensitivity: 0 };
    let batch = [WingLexiconChange { source_id: doc.id.clone(), previous: None, current: Some(doc) }];
    in_transaction(&storage, &mut |tx| store.fold_mutations("2f17c1ab-86b5-48a1-9d46-80e077660701", &batch, 1, &tx.row_store()).map_err(fail));
    assert_eq!(snapshot(&storage).1.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), vec!["high-bits"]);
}

#[test]
fn a_throwing_transaction_leaves_no_lexicon_change() {
    let vector = vector();
    let wing = &vector["wings"][2];
    let (storage, store) = prepared(memory());
    let batch = changes(wing);
    let result = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        store.fold_mutations(wing["wingID"].as_str().unwrap(), &batch, 1, &tx.row_store()).map_err(fail)?;
        Err(fail("injected after the fold"))
    });
    assert!(result.is_err());
    let (counts, references) = snapshot(&storage);
    assert!(counts.is_empty() && references.is_empty());
}

#[test]
fn n_changes_to_one_wing_decode_the_counts_row_once() {
    let (storage, store) = prepared(memory());
    let wing = "2f17c1ab-86b5-48a1-9d46-80e077660701";
    let doc = |i: usize| WingLexiconDocument { id: format!("row-{i}"), revision: 1, digest: format!("d{i}"),
        text: format!("anchor apple word{i}"), raw_state: 0, raw_sensitivity: 0 };
    let seed = [WingLexiconChange { source_id: "row-0".into(), previous: None, current: Some(doc(0)) }];
    in_transaction(&storage, &mut |tx| store.fold_mutations(wing, &seed, 1, &tx.row_store()).map_err(fail));
    let batch: Vec<_> = (1..=64).map(|i| WingLexiconChange { source_id: format!("row-{i}"), previous: None, current: Some(doc(i)) }).collect();
    let before = WingLexiconStore::counts_decodes_on_this_thread();
    in_transaction(&storage, &mut |tx| store.fold_mutations(wing, &batch, 2, &tx.row_store()).map_err(fail));
    assert_eq!(WingLexiconStore::counts_decodes_on_this_thread() - before, 1);
    assert_eq!(snapshot(&storage).1.len(), 65);
}
