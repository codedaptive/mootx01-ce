use super::{ledger_seed, ledger_store};
use corpus_kit::{Algorithm, BM25Parameters, KeywordCorpusCounts, KeywordIndexResidency, NonResidentReason};
use persistence_kit::{IsolationLevel, ResidentIndexBudget, TypedValue};
use std::collections::BTreeSet;

#[test]
fn reservation_and_delete_all() {
    let (_storage, store, ledger) = ledger_store(4096);
    ledger_seed(&store);
    let hits = store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
    assert_eq!(ledger.reserved_bytes(), 720);
    store.clear_all().unwrap();
    assert_eq!(ledger.reserved_bytes(), 0);
    assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts::default()));
    assert!(store.inspect_resident(|resident| resident.is_some()));
    drop(store);
    assert_eq!(ledger.reserved_bytes(), 0);
}

#[test]
fn overlapping_sessions_keep_counts() {
    let (storage, store, _ledger) = ledger_store(4096);
    ledger_seed(&store);
    store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    store.begin_writes();
    let mut first = None;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        first = Some(store.index_into("d", &["gold".into(), "gold".into()], txn.row_store().as_ref())?);
        Ok(())
    }).unwrap();
    store.begin_writes();
    let mut second = None;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        second = Some(store.index_into("a", &["blue".into(), "green".into()], txn.row_store().as_ref())?);
        Ok(())
    }).unwrap();
    let mut second = second.unwrap();
    second.prior_terms = None;
    store.commit_writes(&[second]);
    assert!(store.inspect_resident(|resident| resident.is_none()));
    store.commit_writes(&[first.unwrap()]);
    assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts {
        documents: 4, total_length: 6, postings: 5, distinct_terms: 3,
    }));
}

#[test]
fn store_release() {
    let (_storage, store, ledger) = ledger_store(4096);
    store.index("a", &["red".into()]).unwrap();
    let hits = store.top_k(&["red".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a"]);
    assert_eq!(ledger.reserved_bytes(), 236);
    drop(store);
    assert_eq!(ledger.reserved_bytes(), 0);
}

macro_rules! clear_all_after_refused_cold_build {
    ($name:ident, $budget:expr, $resident:expr, $residency:expr) => {
        #[test]
        fn $name() {
            let (_storage, store, ledger) = ledger_store(4096);
            assert!(ledger.reserve("other", "foreign", 1));
            ledger.configure(ResidentIndexBudget::Bytes(0), Some(4096));
            ledger_seed(&store);
            store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
            assert!(store.inspect_resident(|resident| resident.is_none()));
            assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal));
            ledger.configure(ResidentIndexBudget::Bytes($budget), Some(4096));
            let refusals = ledger.refusal_count();
            store.clear_all().unwrap();
            assert_eq!(store.inspect_resident(|resident| resident.is_some()), $resident);
            assert_eq!(store.residency(), $residency);
            if $resident { assert_eq!(ledger.refusal_count(), refusals); }
        }
    };
}

clear_all_after_refused_cold_build!(clear_all_after_refused_cold_build_granted, 4096, true, KeywordIndexResidency::Resident);
clear_all_after_refused_cold_build!(clear_all_after_refused_cold_build_refused, 0, false,
    KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal));

#[test]
fn refusal_and_recovery() {
    let (storage, store, ledger) = ledger_store(0);
    let (_reference_storage, reference, reference_ledger) = ledger_store(4096);
    ledger_seed(&store);
    ledger_seed(&reference);
    let terms = ["red".into(), "blue".into()];
    let expected = reference.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(), expected);
    assert!(store.inspect_resident(|resident| resident.is_none()));
    assert_eq!(ledger.refusal_count(), 1);
    assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal));
    assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(), expected);
    assert_eq!(ledger.refusal_count(), 2);
    assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts {
        documents: 3, total_length: 4, postings: 4, distinct_terms: 3,
    }));
    store.index("a", &["green".into(), "green".into()]).unwrap();
    store.remove("b").unwrap();
    store.index("d", &["blue".into(), "gold".into()]).unwrap();
    let mut changes = Vec::new();
    store.begin_writes();
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows = txn.row_store();
        changes.push(store.index_into("d", &["green".into()], rows.as_ref())?);
        changes.push(store.index_into("d", &["red".into(), "blue".into()], rows.as_ref())?);
        Ok(())
    }).unwrap();
    store.commit_writes(&changes);
    assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts {
        documents: 3, total_length: 5, postings: 4, distinct_terms: 3,
    }));
    let rows = storage.row_store();
    let postings = rows.query_projected("iix_termfreqs", &["term"], None, &[], None, None).unwrap();
    assert_eq!(postings.len(), 4);
    let terms: BTreeSet<_> = postings.iter().map(|row| match row.get("term") {
        Some(TypedValue::Text(term)) => term.as_str(), other => panic!("unexpected term {other:?}"),
    }).collect();
    assert_eq!(terms, BTreeSet::from(["blue", "green", "red"]));
    let lengths = rows.query_projected("iix_doclens", &["length"], None, &[], None, None).unwrap();
    let mut lengths: Vec<_> = lengths.iter().map(|row| match row.get("length") {
        Some(TypedValue::Int(length)) => *length, other => panic!("unexpected length {other:?}"),
    }).collect();
    lengths.sort();
    assert_eq!(lengths, [1, 2, 2]);
    ledger.configure(ResidentIndexBudget::Bytes(4096), Some(4096));
    let hits = store.top_k(&["green".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
    assert_eq!(store.residency(), KeywordIndexResidency::Resident);
    assert!(store.inspect_resident(|resident| resident.is_some()));
    assert_eq!(ledger.reserved_bytes(), 720);
    assert_eq!(ledger.refusal_count(), 2);
    ledger.configure(ResidentIndexBudget::Bytes(0), Some(4096));
    let next = store.top_k(&["green".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(next.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
    assert_eq!(ledger.refusal_count(), 2);
    assert_eq!(ledger.reserved_bytes(), 720);
    assert_eq!(store.residency(), KeywordIndexResidency::Resident);
    drop(store);
    drop(reference);
    assert_eq!(ledger.reserved_bytes(), 0);
    assert_eq!(reference_ledger.reserved_bytes(), 0);
}
