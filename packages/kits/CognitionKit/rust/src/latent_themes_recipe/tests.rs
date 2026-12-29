// codechi:test rit
use super::*;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use super::support::{NOW, capture, coord_with_parent, dominant, unconfirmed};

// CK-LT-1: two disjoint metadata regimes separate into two latent themes.
// Study drawers (room:study, Prose, Typed, Normal) and work drawers
// (room:work, Code, Voiced, Elevated) share no field-value. Shared values
// would link the regimes, which is why the test uses disjoint ones.
#[test]
fn ck_lt1_two_regimes_separate_into_themes() {
    let (coord, h) = coord_with_parent();
    let mut study_node = String::new();
    for _ in 0..3 {
        let d = capture(
            &coord,
            &h,
            "study",
            ContentKind::Prose,
            CaptureChannel::Typed,
            AdjectiveSensitivity::Normal,
        );
        study_node = d.parent_node_id;
    }
    let mut work_node = String::new();
    for _ in 0..3 {
        let d = capture(
            &coord,
            &h,
            "work",
            ContentKind::Code,
            CaptureChannel::Voiced,
            AdjectiveSensitivity::Elevated,
        );
        work_node = d.parent_node_id;
    }

    let t = run_latent_themes(&coord, &h, unconfirmed(), 2, NOW).expect("themes");
    assert_eq!(t.k, 2);
    // The study/prose field-values cluster together, distinct from work/code.
    let study_label = format!("room:{study_node}");
    let work_label = format!("room:{work_node}");
    let study = dominant(&t, &study_label);
    assert_eq!(
        dominant(&t, "kind:prose"),
        study,
        "study & prose share a theme"
    );
    let work = dominant(&t, &work_label);
    assert_eq!(dominant(&t, "kind:code"), work, "work & code share a theme");
    assert_ne!(
        study, work,
        "the two filing regimes are different latent themes"
    );
}

// CK-LT-2: an empty estate yields no themes, with no panic.
#[test]
fn ck_lt2_empty_estate_has_no_themes() {
    let (coord, h) = coord_with_parent();
    let t = run_latent_themes(&coord, &h, unconfirmed(), 2, NOW).expect("themes");
    assert!(t.loadings.is_empty());
}
