// codechi:test zit
//! admitted_and_hidden_drawers: the admitted drawers and the hidden count from
//! one estate read.

use super::CommunityReviewCoordinator;
use crate::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use std::{path::PathBuf, sync::Arc};

#[test]
fn admitted_and_hidden_come_from_one_read() {
    let estate = Arc::new(FakeEstate::default());
    *estate.drawers.lock().unwrap() = vec![
        drawer("public", NOW, "a", "a", Sensitivity::Normal, true),
        drawer("private", NOW, "b", "b", Sensitivity::Normal, false),
        drawer("secret", NOW, "c", "c", Sensitivity::Secret, true),
    ];
    let coordinator = CommunityReviewCoordinator::new(estate.clone(), PathBuf::new(), Arc::new(|| NOW));
    let (admitted, hidden) = coordinator.admitted_and_hidden_drawers(&restricted()).unwrap();
    let ids: Vec<_> = admitted.into_iter().map(|d| d.id).collect();
    assert_eq!(ids, vec!["public"]);
    assert_eq!(hidden, 2);
    assert_eq!(*estate.reads.lock().unwrap(), 1);
}

#[test]
fn admitted_and_hidden_is_none_for_absent_or_erroring_estate() {
    let estate = Arc::new(FakeEstate::default());
    let coordinator = CommunityReviewCoordinator::new(estate.clone(), PathBuf::new(), Arc::new(|| NOW));
    *estate.absent.lock().unwrap() = true;
    assert!(coordinator.admitted_and_hidden_drawers(&unlock()).is_none());
    *estate.absent.lock().unwrap() = false;
    *estate.read_error.lock().unwrap() = true;
    assert!(coordinator.admitted_and_hidden_drawers(&unlock()).is_none());
}
