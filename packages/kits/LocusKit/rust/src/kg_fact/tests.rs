// codechi:test zit
use super::*;
use super::test_support::sample;

#[test]
fn defaults_match_swift_initializer() {
    let f = sample();
    assert_eq!(f.adjective_bitmap, 0);
    assert_eq!(f.operational_bitmap, 0);
    assert_eq!(f.provenance_bitmap, 0);
    // Zero is a declared raw on every axis, so a zero bitmap decodes each
    // axis to its declared zero case.
    assert_eq!(f.state(), State::Active);
    assert_eq!(f.adjective_sensitivity(), AdjectiveSensitivity::Normal);
    assert_eq!(f.exportability(), AdjectiveExportability::Private);
    assert_eq!(f.trust(), Trust::Verbatim);
}

#[test]
fn trust_decodes_bits_eighteen_through_twenty_three() {
    let mut f = sample();
    f.adjective_bitmap = 1 << 18;
    assert_eq!(f.trust(), Trust::Observed);
    f.adjective_bitmap = 2 << 18;
    assert_eq!(f.trust(), Trust::Imported);
    f.adjective_bitmap = 3 << 18;
    assert_eq!(f.trust(), Trust::Canonical);
    f.adjective_bitmap = 4 << 18;
    assert_eq!(f.trust(), Trust::Derived);
    f.adjective_bitmap = 5 << 18;
    assert_eq!(f.trust(), Trust::Proposed);
}

#[test]
fn trust_fails_closed_to_ambient_for_reserved_raws() {
    let mut f = sample();
    // Raws 7–63 within bits 18–23 are reserved per cookbook §2.3 and
    // decode to Ambient. Raw 6 is Ambient too, so it is outside this range.
    for raw in 7..=63i64 {
        f.adjective_bitmap = raw << 18;
        assert_eq!(f.trust(), Trust::Ambient, "raw {} should decode to Ambient", raw);
    }
}

#[test]
fn trust_ignores_bits_outside_eighteen_through_twenty_three() {
    let mut f = sample();
    // Set bits outside the 18..24 window — accessor must ignore them.
    f.adjective_bitmap = 0xFFF | (1i64 << 16) | (1i64 << 30);
    assert_eq!(f.trust(), Trust::Verbatim);
}

#[test]
fn state_decodes_bits_zero_through_five() {
    let mut f = sample();
    // Cluster A / B / C representatives at their cookbook §2.3 raws.
    f.adjective_bitmap = 1; // raw 1, bits 0–5
    assert_eq!(f.state(), State::Pending);
    f.adjective_bitmap = 16;
    assert_eq!(f.state(), State::Superseded);
    f.adjective_bitmap = 18;
    assert_eq!(f.state(), State::Withdrawn);
    f.adjective_bitmap = 33;
    assert_eq!(f.state(), State::Tombstoned);
}

#[test]
fn state_fails_closed_to_rejected_for_reserved_raws() {
    let mut f = sample();
    // Reserved per-cluster gaps decode to Rejected, outside the believed set.
    for raw in [4i64, 15, 20, 31, 34, 63] {
        f.adjective_bitmap = raw;
        assert_eq!(f.state(), State::Rejected, "raw {raw} should fail closed to Rejected");
    }
}

#[test]
fn adjective_sensitivity_decodes_bits_six_through_eleven() {
    let mut f = sample();
    // Sensitivity raws (0,16,32,48) shifted into bits 6–11.
    f.adjective_bitmap = 16 << 6;
    assert_eq!(f.adjective_sensitivity(), AdjectiveSensitivity::Elevated);
    f.adjective_bitmap = 32 << 6;
    assert_eq!(f.adjective_sensitivity(), AdjectiveSensitivity::Restricted);
    f.adjective_bitmap = 48 << 6;
    assert_eq!(f.adjective_sensitivity(), AdjectiveSensitivity::Secret);
}

#[test]
fn exportability_decodes_bits_twelve_through_seventeen() {
    let mut f = sample();
    // Exportability raw 32 shifted into bits 12–17 is Public; raw 0 Private.
    f.adjective_bitmap = 32 << 12;
    assert_eq!(f.exportability(), AdjectiveExportability::Public);
    f.adjective_bitmap = 0;
    assert_eq!(f.exportability(), AdjectiveExportability::Private);
}

#[test]
fn all_four_axes_coexist_without_cross_talk() {
    // Compose a bitmap carrying a distinct non-default value on each of
    // the four 6-bit axes and assert every accessor reads only its own
    // field — proves the masks/shifts do not bleed into neighbours.
    let mut f = sample();
    f.adjective_bitmap = 2            // state    = Contested (raw 2,  bits 0–5)
        | (48 << 6)                   // sens     = Secret    (raw 48, bits 6–11)
        | (32 << 12)                  // export   = Public    (raw 32, bits 12–17)
        | (3 << 18); // trust    = Canonical (raw 3,  bits 18–23)
    assert_eq!(f.state(), State::Contested);
    assert_eq!(f.adjective_sensitivity(), AdjectiveSensitivity::Secret);
    assert_eq!(f.exportability(), AdjectiveExportability::Public);
    assert_eq!(f.trust(), Trust::Canonical);
}

#[test]
fn equality_includes_every_field() {
    let f1 = sample();
    let mut f2 = sample();
    assert_eq!(f1, f2);
    f2.subject = "bob".to_string();
    assert_ne!(f1, f2);
    let mut f3 = sample();
    f3.template_bitmap = 1 << 9;
    assert_ne!(f1, f3);
}
