// codechi:test zit
//! Hidden drawer counts for a review unlock.

use crate::community::review::CommunityReviewUnlock;
use crate::test_support::community::review::{drawer, unlock};
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;

#[test]
fn counts_restricted_and_secret_drawers() {
    let drawers = [
        drawer("1", 0, "study", "record", Sensitivity::Normal, false),
        drawer("2", 0, "study", "record", Sensitivity::Restricted, false),
        drawer("3", 0, "study", "record", Sensitivity::Secret, false),
    ];
    assert_eq!(unlock().hidden_count(&drawers), 2);
}

#[test]
fn all_admitted_drawers_have_no_hidden_count() {
    let drawers = [
        drawer("1", 0, "study", "record", Sensitivity::Normal, false),
        drawer("2", 0, "study", "record", Sensitivity::Normal, false),
    ];
    assert_eq!(unlock().hidden_count(&drawers), 0);
}

#[test]
fn empty_drawers_have_no_hidden_count() {
    assert_eq!(unlock().hidden_count(&[]), 0);
}

#[test]
fn tombstoned_restricted_drawer_is_not_counted() {
    let mut d = drawer("1", 0, "study", "record", Sensitivity::Restricted, false);
    d.tombstoned_at = Some(1000);
    assert_eq!(unlock().hidden_count(&[d]), 0);
}

#[test]
fn system_restricted_drawer_is_not_counted() {
    let mut d = drawer("1", 0, "study", "record", Sensitivity::Restricted, false);
    d.added_by = "system:x".into();
    assert_eq!(unlock().hidden_count(&[d]), 0);
}

#[test]
fn exportable_only_counts_non_public_drawers() {
    let unlock = CommunityReviewUnlock::new(Sensitivity::Elevated, true);
    let drawers = [
        drawer("1", 0, "study", "record", Sensitivity::Normal, false),
        drawer("2", 0, "study", "record", Sensitivity::Normal, true),
    ];
    assert_eq!(unlock.hidden_count(&drawers), 1);
}

#[test]
fn hidden_count_is_not_capped() {
    let drawers: Vec<_> = (0..25)
        .map(|i| drawer(&i.to_string(), 0, "study", "record", Sensitivity::Restricted, false))
        .collect();
    assert_eq!(unlock().hidden_count(&drawers), 25);
}
