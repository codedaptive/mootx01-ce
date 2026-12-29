// codechi:test zit
use super::*;
use crate::association::Association;
use crate::estate_types::LatticeAnchor;

fn a_with(bits: i64) -> Association {
    let mut a = Association::new(
        "a".to_string(),
        "w".to_string(),
        "r".to_string(),
        "w".to_string(),
        "r".to_string(),
        "label".to_string(),
        LatticeAnchor::udc("547"),
        "u".to_string(),
        0,
    );
    a.operational_bitmap = bits;
    a
}

#[test]
fn signal_sources_individual_bits_match_cookbook() {
    assert_eq!(AssociationSignalSources::CO_RECALL.raw_value(), 1 << 0);
    assert_eq!(AssociationSignalSources::CO_CONFIRMED.raw_value(), 1 << 1);
    assert_eq!(AssociationSignalSources::DREAM_PAIRING.raw_value(), 1 << 2);
    assert_eq!(
        AssociationSignalSources::VECTOR_SIMILARITY.raw_value(),
        1 << 3
    );
    assert_eq!(AssociationSignalSources::SHARED_ENTITY.raw_value(), 1 << 4);
    assert_eq!(AssociationSignalSources::EXPLICIT_HUMAN.raw_value(), 1 << 5);
    assert_eq!(
        AssociationSignalSources::FINGERPRINT_SIMILARITY.raw_value(),
        1 << 6
    );
    assert_eq!(AssociationSignalSources::CROSS_ESTATE.raw_value(), 1 << 7);
    assert_eq!(AssociationSignalSources::CROSS_TIER.raw_value(), 1 << 8);
    assert_eq!(AssociationSignalSources::ACTION_OUTCOME.raw_value(), 1 << 9);
}

#[test]
fn signal_sources_decodes_each_bit() {
    for shift in 0..=9i64 {
        let set = a_with(1 << shift).signal_sources_seen();
        assert!(set.contains(AssociationSignalSources(1 << shift)));
    }
}

#[test]
fn signal_sources_is_a_bitset_multiple_can_coexist() {
    let raw = AssociationSignalSources::CO_RECALL.raw_value()
        | AssociationSignalSources::VECTOR_SIMILARITY.raw_value()
        | AssociationSignalSources::EXPLICIT_HUMAN.raw_value();
    let set = a_with(raw).signal_sources_seen();
    assert!(set.contains(AssociationSignalSources::CO_RECALL));
    assert!(set.contains(AssociationSignalSources::VECTOR_SIMILARITY));
    assert!(set.contains(AssociationSignalSources::EXPLICIT_HUMAN));
    // A bit that was not set is absent.
    assert!(!set.contains(AssociationSignalSources::CROSS_TIER));
}

#[test]
fn signal_sources_masks_reserved_and_higher_bits() {
    // Reserved bits 10–11 and bits in higher axes must not appear in
    // the set.
    let raw = (1 << 10) | (1 << 11) | (1 << 12) | (1 << 18);
    let set = a_with(raw).signal_sources_seen();
    // Only assigned bits 0–11 survive the mask; the decay/arity bits
    // (12, 18) are stripped. Bits 10–11 are within the mask but
    // unassigned, so they round-trip as raw bits without a named member.
    assert_eq!(set.raw_value(), (1 << 10) | (1 << 11));
}

#[test]
fn decay_class_decodes_scale_gapped_raws() {
    assert_eq!(a_with(0).decay_class(), AssociationDecayClass::Pinned);
    assert_eq!(a_with(16 << 12).decay_class(), AssociationDecayClass::Slow);
    assert_eq!(
        a_with(32 << 12).decay_class(),
        AssociationDecayClass::Normal
    );
    assert_eq!(a_with(48 << 12).decay_class(), AssociationDecayClass::Fast);
}

#[test]
fn decay_class_scale_gap_sentinels_fall_back_to_pinned() {
    for raw in [1i64, 8, 15, 17, 31, 33, 47, 49, 63] {
        assert_eq!(
            a_with(raw << 12).decay_class(),
            AssociationDecayClass::Pinned
        );
    }
}

#[test]
fn decay_class_ordering_matches_raw_values() {
    assert!(AssociationDecayClass::Pinned < AssociationDecayClass::Slow);
    assert!(AssociationDecayClass::Slow < AssociationDecayClass::Normal);
    assert!(AssociationDecayClass::Normal < AssociationDecayClass::Fast);
}

#[test]
fn arity_field_decodes_correctly() {
    assert_eq!(a_with(0).arity(), AssociationArity::Binary);
    assert_eq!(a_with(1 << 18).arity(), AssociationArity::NAry);
    // Reserved raws 2–3 fall back to Binary.
    assert_eq!(a_with(2 << 18).arity(), AssociationArity::Binary);
    assert_eq!(a_with(3 << 18).arity(), AssociationArity::Binary);
}

#[test]
fn composite_operational_round_trips_all_axes() {
    // signals = co_recall | shared_entity | bits 0,4
    // decay_class = Normal(32)<<12 | arity = NAry(1)<<18
    let raw: i64 = (1 << 0) | (1 << 4) | (32 << 12) | (1 << 18);
    let a = a_with(raw);
    let set = a.signal_sources_seen();
    assert!(set.contains(AssociationSignalSources::CO_RECALL));
    assert!(set.contains(AssociationSignalSources::SHARED_ENTITY));
    assert!(!set.contains(AssociationSignalSources::CO_CONFIRMED));
    assert_eq!(a.decay_class(), AssociationDecayClass::Normal);
    assert_eq!(a.arity(), AssociationArity::NAry);
}

#[test]
fn unknown_bits_above_layout_are_ignored() {
    let a = a_with(i64::MIN);
    // bits 0–19 are zero in i64::MIN (sign bit is bit 63), so every
    // accessor returns the zero-case default and an empty signal set.
    assert_eq!(a.signal_sources_seen().raw_value(), 0);
    assert_eq!(a.decay_class(), AssociationDecayClass::Pinned);
    assert_eq!(a.arity(), AssociationArity::Binary);
}
