// codechi:test zit
//! Pins 1 to 3: the bit's position and decode, and an insert, set and clear touching bit 14 only.

use locus_kit::kg_fact::KGFact;
use locus_kit::kg_fact_operational::{
    KGAssertionKind, KGConfidenceBand, KGExtractorClass, KGSpecificity,
};

use super::support::{each_store, fact};

#[test]
fn bit_position_and_decode() {
    assert_eq!(KGFact::FACT_VECTORS_INDEXED_FLAG, 1 << 14);
    assert!(!fact("a", 0).is_fact_vectors_indexed());
    // All five §5.6 axes at their widest raws, bit 14 clear.
    let axes: i64 = 5 | (3 << 4) | (6 << 7) | (6 << 10) | (1 << 13);
    assert!(!fact("b", axes).is_fact_vectors_indexed());
    let set = fact("c", axes | KGFact::FACT_VECTORS_INDEXED_FLAG);
    assert!(set.is_fact_vectors_indexed());
    assert_eq!(set.extractor_class(), KGExtractorClass::Federated);
    assert_eq!(set.assertion_kind(), KGAssertionKind::Contradicted);
    assert_eq!(set.specificity(), KGSpecificity::Instance);
    assert_eq!(set.confidence_band(), KGConfidenceBand::Certain);
    assert!(set.is_canonical());
}

#[test]
fn insert_masks_and_set_clear_isolated() {
    each_store("insert", |store| {
        let axes: i64 = 2 | (1 << 13);
        store.add_kg_fact(&fact("f1", axes | KGFact::FACT_VECTORS_INDEXED_FLAG)).unwrap();
        let inserted = store.get_kg_fact("f1").unwrap().expect("f1");
        assert!(!inserted.is_fact_vectors_indexed(), "a new row has no vectors yet");
        assert_eq!(inserted.operational_bitmap, axes, "the other operational bits survive the mask");

        assert_eq!(store.set_fact_vectors_indexed("f1", true).unwrap(), 1);
        assert_eq!(store.set_fact_vectors_indexed("f1", true).unwrap(), 0, "already set");
        let set = store.get_kg_fact("f1").unwrap().expect("f1");
        assert!(set.is_fact_vectors_indexed());
        assert_eq!(set.operational_bitmap, axes | KGFact::FACT_VECTORS_INDEXED_FLAG);

        assert_eq!(store.set_fact_vectors_indexed("f1", false).unwrap(), 1);
        let cleared = store.get_kg_fact("f1").unwrap().expect("f1");
        assert_eq!(cleared.operational_bitmap, axes);
        assert_eq!(store.set_fact_vectors_indexed("missing", true).unwrap(), 0);
    });
}
