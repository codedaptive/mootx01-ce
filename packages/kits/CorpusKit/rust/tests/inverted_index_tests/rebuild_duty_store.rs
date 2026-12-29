use super::{ledger_seed, ledger_store};
use corpus_kit::{Algorithm, AsideBuildOutcome, BM25Parameters, BM25RebuildOutcome, KeywordCorpusCounts,
    KeywordIndexResidency, NonResidentReason};
use persistence_kit::{BackendConfiguration, EstateConfiguration, IsolationLevel, ResidentIndexBudget,
    ResidentMemoryLedger, ResidencyHint, Storage};
use std::sync::Arc;

#[test]
fn dropped_store_builds_on_granted_query() {
    for cannot_apply in [false, true] {
        let (storage, store, ledger) = ledger_store(4096);
        let (_reference_storage, reference, _) = ledger_store(4096);
        for index in [&store, &reference] {
            index.index("a", &["red".into(), "blue".into()]).unwrap();
            index.index("b", &["blue".into()]).unwrap();
        }
        let terms = vec!["blue".into(), "green".into()];
        store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        if cannot_apply {
            store.begin_writes();
            let mut change = None;
            storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                change = Some(store.index_into("c", &["blue".into(), "green".into()], txn.row_store().as_ref())?);
                Ok(())
            }).unwrap();
            let mut change = change.unwrap();
            change.prior_terms = None;
            store.commit_writes(&[change]);
            assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild));
        } else {
            ledger.configure(ResidentIndexBudget::Bytes(ledger.reserved_bytes()), Some(4096));
            store.index("c", &["blue".into(), "green".into()]).unwrap();
            assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal));
        }
        assert!(store.inspect_resident(|resident| resident.is_none()));
        reference.index("c", &["blue".into(), "green".into()]).unwrap();
        let expected = reference.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        ledger.configure(ResidentIndexBudget::Bytes(4096), Some(4096));
        assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(), expected);
        assert_eq!(store.residency(), KeywordIndexResidency::Resident);
        assert!(store.inspect_resident(|resident| resident.is_some()));
        assert_eq!(ledger.reserved_bytes(), 732);
        let refusals = ledger.refusal_count();
        ledger.configure(ResidentIndexBudget::Bytes(0), Some(4096));
        assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(), expected);
        assert_eq!(ledger.reserved_bytes(), 732);
        assert_eq!(ledger.refusal_count(), refusals);
        assert_eq!(store.residency(), KeywordIndexResidency::Resident);
    }
}

#[test]
fn counts_survive_drop() {
    for cannot_apply in [false, true] {
        let (storage, store, ledger) = ledger_store(4096);
        ledger_seed(&store);
        store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        if cannot_apply {
            store.begin_writes();
            let mut change = None;
            storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                change = Some(store.index_into("a", &["blue".into(), "gold".into()], txn.row_store().as_ref())?);
                Ok(())
            }).unwrap();
            let mut change = change.unwrap();
            change.prior_terms = None;
            store.commit_writes(&[change]);
            assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts {
                documents: 3, total_length: 4, postings: 4, distinct_terms: 3,
            }));
            assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild));
        } else {
            ledger.configure(ResidentIndexBudget::Bytes(720), Some(4096));
            store.index("d", &["blue".into(), "gold".into()]).unwrap();
            assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal));
            assert_eq!(ledger.reserved_bytes(), 0);
            assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts {
                documents: 4, total_length: 6, postings: 6, distinct_terms: 4,
            }));
        }
        assert!(store.inspect_resident(|resident| resident.is_none()));
    }
}

#[test]
fn aside_charge_is_additive_while_resident_remains_charged() {
    let (_storage, store, ledger) = ledger_store(4096);
    ledger_seed(&store);
    store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(ledger.reserved_bytes(), 720);
    let mut checked = false;
    let outcome = store.seam_build_aside(&mut || {
        assert_eq!(ledger.reserved_bytes(), 1440);
        assert!(store.inspect_resident(|resident| resident.is_some()));
        checked = true;
        true
    }).unwrap();
    assert!(checked);
    let (index, token) = match outcome {
        AsideBuildOutcome::Built(index, token) => (index, token),
        _ => panic!("aside build did not complete"),
    };
    assert!(store.seam_catch_up_and_publish(index, token));
    assert_eq!(ledger.reserved_bytes(), 720);
}

#[test]
fn residency_precedence() {
    for (hint, refusal, drop_first, expected) in [
        (ResidencyHint::DiskBacked, false, false, KeywordIndexResidency::NonResident(NonResidentReason::DiskBacked)),
        (ResidencyHint::RamResident, true, true, KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal)),
        (ResidencyHint::RamResident, false, true, KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild)),
        (ResidencyHint::RamResident, false, false, KeywordIndexResidency::Resident),
    ] {
        let mut config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
        config.residency_hint = hint;
        let storage: Arc<dyn Storage> = Arc::new(persistence_kit::inmemory::InMemoryStorage::new(config));
        let ledger = Box::leak(Box::new(ResidentMemoryLedger::new(ResidentIndexBudget::Bytes(4096), Some(4096))));
        let store = corpus_kit::InvertedIndexStore::open_with_resident_memory_ledger(&storage, ledger).unwrap();
        ledger_seed(&store);
        store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        if drop_first {
            store.begin_writes();
            let mut change = None;
            storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                change = Some(store.index_into("a", &["blue".into()], txn.row_store().as_ref())?);
                Ok(())
            }).unwrap();
            let mut change = change.unwrap();
            change.prior_terms = None;
            store.commit_writes(&[change]);
        }
        if refusal {
            ledger.configure(ResidentIndexBudget::Bytes(0), Some(4096));
            assert_eq!(store.seam_run_rebuild_duty(&mut || true).unwrap(), BM25RebuildOutcome::Refused);
        }
        assert_eq!(store.residency(), expected);
    }
}

#[test]
fn delete_all_with_sessions() {
    for second_session in [false, true] {
        let (_storage, store, _) = ledger_store(4096);
        ledger_seed(&store);
        store.top_k(&["blue".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        if second_session { store.begin_writes(); }
        store.clear_all().unwrap();
        assert_eq!(store.corpus_counts(), if second_session { None } else { Some(KeywordCorpusCounts::ZERO) });
        assert_eq!(store.inspect_resident(|resident| resident.is_some()), !second_session);
        if second_session { store.commit_writes(&[]); }
    }
}
