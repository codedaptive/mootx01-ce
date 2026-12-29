use crate::setup::{ledger_estate, open_engine};
use crate::setup::bm25_overlay::words;
use corpus_kit::{Algorithm, BM25Parameters, KeywordIndexResidency, NonResidentReason};
use persistence_kit::ResidencyHint;

#[test]
fn refused_answers_equal_resident() {
    let (_a, _, resident, _) = ledger_estate(10_000, ResidencyHint::RamResident);
    let (_b, _, refused, ledger) = ledger_estate(0, ResidencyHint::RamResident);
    for store in [&resident, &refused] {
        store.top_k(&words(&["beta"]), 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        store.index("d", &words(&["beta"])).unwrap();
        store.index("a", &words(&["gamma", "beta"])).unwrap();
        store.remove("c").unwrap();
    }
    for terms in [words(&["beta"]), words(&["alpha", "gamma"]), words(&["missing"])] {
        for k in [1, 2, 10] {
            for algorithm in [Algorithm::Wand, Algorithm::BlockMaxWand] {
                assert_eq!(refused.top_k(&terms, k, BM25Parameters::default(), algorithm).unwrap(),
                    resident.top_k(&terms, k, BM25Parameters::default(), algorithm).unwrap());
            }
            let allowed = |id: &str| id != "a";
            assert_eq!(refused.top_k_within(&terms, k, BM25Parameters::default(), &allowed).unwrap(),
                resident.top_k_within(&terms, k, BM25Parameters::default(), &allowed).unwrap());
        }
    }
    assert!(ledger.refusal_count() > 0);
    assert!(refused.inspect_resident(|r| r.is_none()));
}

#[test]
fn disk_backed_caches_nothing() {
    let (_a, _, disk, ledger) = ledger_estate(10_000, ResidencyHint::DiskBacked);
    let (_b, _, resident, _) = ledger_estate(10_000, ResidencyHint::RamResident);
    let terms = words(&["alpha", "beta"]);
    assert_eq!(disk.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(),
        resident.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap());
    assert!(disk.inspect_resident(|r| r.is_none()));
    assert_eq!(ledger.reserved_bytes(), 0);
    assert_eq!(ledger.refusal_count(), 0);
    assert_eq!(disk.residency(), KeywordIndexResidency::NonResident(NonResidentReason::DiskBacked));
}

#[test]
fn engine_reports_residency() {
    for (hint, expected) in [(ResidencyHint::RamResident, KeywordIndexResidency::Resident),
        (ResidencyHint::DiskBacked, KeywordIndexResidency::NonResident(NonResidentReason::DiskBacked))] {
        let (_scratch, storage, _store, _) = ledger_estate(10_000, hint);
        let engine = open_engine(&storage);
        engine.bm25_top_k_by_source("beta", 10).unwrap();
        assert_eq!(engine.keyword_index_residency(), expected);
    }
}

