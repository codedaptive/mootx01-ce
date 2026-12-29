// codechi:test zit
//! The dreaming-recalc-required flag at adjective bit 26.
//!
//! Dreaming_recalc_required (cookbook §2.3 bit 26)

#[test]
fn dreaming_recalc_required_at_bit_26() {
    use locus_kit::drawer::Drawer;
    // Default zero ⇒ flag false.
    let mut d = Drawer::new("d", "c", "test-parent", "test", 0, "minilm-v6");
    assert!(!d.dreaming_recalc_required());

    // Bit 26 set ⇒ flag true.
    d.adjective_bitmap = 1i64 << 26;
    assert!(d.dreaming_recalc_required());

    // Bit 27 set without bit 26 ⇒ flag false (no bleed from upper bits).
    d.adjective_bitmap = 1i64 << 27;
    assert!(!d.dreaming_recalc_required());
}

#[test]
fn dreaming_recalc_required_composes_with_other_fields() {
    use locus_kit::adjectives::{State, Trust};
    use locus_kit::drawer::Drawer;
    let raw: i64 = State::Active.raw_value() | (Trust::Canonical.raw_value() << 18) | (1i64 << 26);
    let mut d = Drawer::new("d", "c", "test-parent", "test", 0, "minilm-v6");
    d.adjective_bitmap = raw;
    assert_eq!(d.adjective_bitmap & 0x3F, State::Active.raw_value());
    assert_eq!(
        (d.adjective_bitmap >> 18) & 0x3F,
        Trust::Canonical.raw_value()
    );
    assert!(d.dreaming_recalc_required());
}
