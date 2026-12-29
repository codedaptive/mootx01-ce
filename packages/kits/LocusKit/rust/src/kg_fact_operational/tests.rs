// codechi:test zit
use super::*;
use super::test_support::f_with;

#[test]
fn extractor_class_decodes_low_four_bits() {
    for (raw, expected) in [
        (0, KGExtractorClass::Manual),
        (1, KGExtractorClass::FoundationModel),
        (2, KGExtractorClass::SpecializedModel),
        (3, KGExtractorClass::RulesBased),
        (4, KGExtractorClass::ImportedKG),
        (5, KGExtractorClass::Federated),
    ] {
        assert_eq!(f_with(raw).extractor_class(), expected);
    }
}

#[test]
fn extractor_class_reserved_raws_fall_back_to_manual() {
    for raw in 6..=15i64 {
        assert_eq!(f_with(raw).extractor_class(), KGExtractorClass::Manual);
    }
}

#[test]
fn assertion_kind_decodes_bits_four_through_six() {
    assert_eq!(f_with(0).assertion_kind(), KGAssertionKind::Asserted);
    assert_eq!(f_with(1 << 4).assertion_kind(), KGAssertionKind::Inferred);
    assert_eq!(
        f_with(2 << 4).assertion_kind(),
        KGAssertionKind::Hypothesized
    );
    assert_eq!(
        f_with(3 << 4).assertion_kind(),
        KGAssertionKind::Contradicted
    );
    assert_eq!(f_with(4 << 4).assertion_kind(), KGAssertionKind::Asserted);
}

#[test]
fn specificity_decodes_scale_gapped_raws() {
    assert_eq!(f_with(0).specificity(), KGSpecificity::General);
    assert_eq!(f_with(2 << 7).specificity(), KGSpecificity::Domain);
    assert_eq!(f_with(4 << 7).specificity(), KGSpecificity::Specific);
    assert_eq!(f_with(6 << 7).specificity(), KGSpecificity::Instance);
}

#[test]
fn specificity_scale_gap_sentinels_fall_back_to_general() {
    for raw in [1i64, 3, 5, 7] {
        assert_eq!(f_with(raw << 7).specificity(), KGSpecificity::General);
    }
}

#[test]
fn specificity_ordering_matches_raw_values() {
    assert!(KGSpecificity::General < KGSpecificity::Domain);
    assert!(KGSpecificity::Domain < KGSpecificity::Specific);
    assert!(KGSpecificity::Specific < KGSpecificity::Instance);
}

#[test]
fn confidence_band_decodes_bits_ten_through_twelve() {
    assert_eq!(f_with(0).confidence_band(), KGConfidenceBand::Unknown);
    assert_eq!(f_with(1 << 10).confidence_band(), KGConfidenceBand::Low);
    assert_eq!(f_with(2 << 10).confidence_band(), KGConfidenceBand::Medium);
    assert_eq!(f_with(4 << 10).confidence_band(), KGConfidenceBand::High);
    assert_eq!(f_with(6 << 10).confidence_band(), KGConfidenceBand::Certain);
}

#[test]
fn confidence_band_scale_gap_sentinels_fall_back_to_unknown() {
    for raw in [3i64, 5, 7] {
        assert_eq!(
            f_with(raw << 10).confidence_band(),
            KGConfidenceBand::Unknown
        );
    }
}

#[test]
fn confidence_band_ordering_matches_raw_values() {
    assert!(KGConfidenceBand::Unknown < KGConfidenceBand::Low);
    assert!(KGConfidenceBand::Low < KGConfidenceBand::Medium);
    assert!(KGConfidenceBand::Medium < KGConfidenceBand::High);
    assert!(KGConfidenceBand::High < KGConfidenceBand::Certain);
}

#[test]
fn is_canonical_is_bit_thirteen() {
    assert!(!f_with(0).is_canonical());
    assert!(f_with(1 << 13).is_canonical());
    // The neighbouring bits: the confidence band's top bit and bit 14.
    assert!(!f_with((1 << 14) | (1 << 12)).is_canonical());
}

// is_provisional (bit 15): the four flag tests.

#[test]
fn is_provisional_defaults_to_false() {
    assert!(!f_with(0).is_provisional());
}

#[test]
fn is_provisional_is_bit_fifteen() {
    let fact = f_with(KGFact::PROVISIONAL_MASK);
    assert!(fact.is_provisional());
    assert_eq!(KGFact::PROVISIONAL_MASK, 1 << KGFact::PROVISIONAL_BIT);
    assert_eq!(KGFact::PROVISIONAL_BIT, 15);
    // Bit 14 (fact_vectors_indexed) never reads provisional.
    assert!(!f_with(1 << 14).is_provisional());
    assert!(!fact.is_canonical());
    assert_eq!(fact.confidence_band(), KGConfidenceBand::Unknown);
}

#[test]
fn clearing_is_provisional_leaves_every_other_bit() {
    let others: i64 = 2 | (1 << 4) | (4 << 7) | (6 << 10) | (1 << 13) | (1 << 14);
    let accepted = f_with((others | KGFact::PROVISIONAL_MASK) & !KGFact::PROVISIONAL_MASK);
    assert!(!accepted.is_provisional());
    assert_eq!(accepted.operational_bitmap, others);
    assert_eq!(accepted.extractor_class(), KGExtractorClass::SpecializedModel);
    assert_eq!(accepted.confidence_band(), KGConfidenceBand::Certain);
    assert!(accepted.is_canonical());
    assert!(!f_with(others).is_provisional());
}

#[test]
fn is_provisional_survives_a_store_round_trip() {
    let store = crate::drawer_store_inmemory::InMemoryDrawerStore::new(0, None).unwrap();
    let mut fact = f_with((4 << 10) | KGFact::PROVISIONAL_MASK);
    fact.source_drawer_id = String::new();
    crate::drawer_store::DrawerStore::add_kg_fact(&store, &fact).unwrap();
    let loaded = crate::drawer_store::DrawerStore::get_kg_fact(&store, "f").unwrap().unwrap();
    assert!(loaded.is_provisional());
    assert_eq!(loaded.operational_bitmap, fact.operational_bitmap);
}
