// codechi:test zit
//! CommunityReviewUnlock: its sidecar scope and which drawers it admits.

use crate::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use crate::community::review::CommunityReviewUnlock;

#[test]
fn review_unlock_scope_and_upward_sensitivity() {
    let u = CommunityReviewUnlock::new(Sensitivity::Elevated, true);
    assert_eq!(u.sidecar_scope(), "16-exportable");
    assert_eq!(unlock().sidecar_scope(), "16");
    let mut d = drawer(OLD, NOW, "x", "y", Sensitivity::Normal, true);
    d.adjective_bitmap |= 17 << 6;
    assert!(!u.admits(&d));
    d.adjective_bitmap = (1 << 6) | (32 << 12);
    assert!(u.admits(&d));
    d.adjective_bitmap = 1 << 6;
    assert!(!u.admits(&d));
}
