// codechi:test zit
use super::CommunityReviewCoordinator;
use crate::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use std::{path::PathBuf, sync::Arc};

#[test]
fn admitted_drawers_filter_by_unlock() {
    let estate = Arc::new(FakeEstate::default());
    *estate.drawers.lock().unwrap() = vec![
        drawer("public", NOW, "a", "a", Sensitivity::Normal, true),
        drawer("private", NOW, "b", "b", Sensitivity::Normal, false),
        drawer("secret", NOW, "c", "c", Sensitivity::Secret, true),
    ];
    let coordinator = CommunityReviewCoordinator::new(estate, PathBuf::new(), Arc::new(|| NOW));
    let ids: Vec<_> = coordinator.admitted_drawers(&restricted()).unwrap().into_iter().map(|d| d.id).collect();
    assert_eq!(ids, vec!["public"]);
}

#[test]
fn admitted_drawers_is_none_for_absent_or_erroring_estate() {
    let estate = Arc::new(FakeEstate::default());
    let coordinator = CommunityReviewCoordinator::new(estate.clone(), PathBuf::new(), Arc::new(|| NOW));
    *estate.absent.lock().unwrap() = true;
    assert!(coordinator.admitted_drawers(&unlock()).is_none());
    *estate.absent.lock().unwrap() = false;
    *estate.read_error.lock().unwrap() = true;
    assert!(coordinator.admitted_drawers(&unlock()).is_none());
}
