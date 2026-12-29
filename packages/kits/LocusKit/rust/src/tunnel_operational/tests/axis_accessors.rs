// codechi:test zit
use super::support::t_with;
use crate::tunnel_operational::{
    TunnelDirection, TunnelLifecycle, TunnelOriginClass, TunnelStrength,
};

#[test]
fn direction_decodes_low_three_bits() {
    assert_eq!(t_with(0).direction(), TunnelDirection::Directional);
    assert_eq!(t_with(1).direction(), TunnelDirection::Bidirectional);
    assert_eq!(t_with(2).direction(), TunnelDirection::Symmetric);
    assert_eq!(t_with(3).direction(), TunnelDirection::Hub);
    assert_eq!(t_with(4).direction(), TunnelDirection::Directional);
}

#[test]
fn lifecycle_decodes_bits_three_through_five() {
    assert_eq!(t_with(0).lifecycle(), TunnelLifecycle::Active);
    assert_eq!(t_with(1 << 3).lifecycle(), TunnelLifecycle::Proposed);
    assert_eq!(t_with(2 << 3).lifecycle(), TunnelLifecycle::Superseded);
    assert_eq!(t_with(3 << 3).lifecycle(), TunnelLifecycle::Withdrawn);
    // Undeclared raws 4-7 decode to Withdrawn, never Active (LOCUSKIT_SPEC § B-8c).
    for raw in 4_i64..=7 {
        assert_eq!(
            t_with(raw << 3).lifecycle(),
            TunnelLifecycle::Withdrawn,
            "undeclared lifecycle raw {raw} must read as Withdrawn"
        );
    }
}

#[test]
fn origin_class_decodes_bits_six_through_eight() {
    assert_eq!(t_with(0).origin_class(), TunnelOriginClass::UserExplicit);
    assert_eq!(t_with(1 << 6).origin_class(), TunnelOriginClass::Derived);
    assert_eq!(t_with(2 << 6).origin_class(), TunnelOriginClass::Imported);
    assert_eq!(
        t_with(3 << 6).origin_class(),
        TunnelOriginClass::FederatedSync
    );
    assert_eq!(t_with(4 << 6).origin_class(), TunnelOriginClass::Migration);
    assert_eq!(
        t_with(5 << 6).origin_class(),
        TunnelOriginClass::UserExplicit
    );
}

#[test]
fn strength_decodes_scale_gapped_raws() {
    assert_eq!(t_with(0).strength(), TunnelStrength::Weak);
    assert_eq!(t_with(2 << 9).strength(), TunnelStrength::Normal);
    assert_eq!(t_with(4 << 9).strength(), TunnelStrength::Strong);
    assert_eq!(t_with(6 << 9).strength(), TunnelStrength::LoadBearing);
}

#[test]
fn strength_scale_gap_sentinels_fall_back_to_weak() {
    assert_eq!(t_with(1 << 9).strength(), TunnelStrength::Weak);
    assert_eq!(t_with(3 << 9).strength(), TunnelStrength::Weak);
    assert_eq!(t_with(5 << 9).strength(), TunnelStrength::Weak);
    assert_eq!(t_with(7 << 9).strength(), TunnelStrength::Weak);
}

#[test]
fn strength_ordering_matches_raw_values() {
    assert!(TunnelStrength::Weak < TunnelStrength::Normal);
    assert!(TunnelStrength::Normal < TunnelStrength::Strong);
    assert!(TunnelStrength::Strong < TunnelStrength::LoadBearing);
}

#[test]
fn has_inverse_is_bit_twelve() {
    assert!(!t_with(0).has_inverse());
    assert!(t_with(1 << 12).has_inverse());
    assert!(!t_with((1 << 13) | (1 << 11)).has_inverse());
}

#[test]
fn unknown_bits_above_layout_are_ignored() {
    let t = t_with(i64::MIN);
    // bits 0–12 are zero in i64::MIN (sign bit is bit 63), so every
    // accessor returns the zero-case default.
    assert_eq!(t.direction(), TunnelDirection::Directional);
    assert_eq!(t.lifecycle(), TunnelLifecycle::Active);
    assert_eq!(t.origin_class(), TunnelOriginClass::UserExplicit);
    assert_eq!(t.strength(), TunnelStrength::Weak);
    assert!(!t.has_inverse());
}
