//! `Fixture`: a scratch layout directory, a `FakeEstate` and the review
//! coordinator over them, its clock at `NOW`.

use locus_kit::drawer::Drawer;
use serde_json::Value;
use std::{fs, sync::{Arc, Mutex}};

use super::fake_estate::FakeEstate;
use super::review_fake_constants::NOW;
use crate::community::review::{CommunityReviewCoordinator, CommunityReviewUnlock};
use crate::review::ReviewKind;
use crate::test_support::ScratchDir;

pub struct Fixture { pub _dir: ScratchDir, pub estate: Arc<FakeEstate>, pub coordinator: CommunityReviewCoordinator }
impl Fixture {
    pub fn new(drawers: Vec<Drawer>) -> Self {
        let dir = ScratchDir::new("community-review-unit");
        fs::create_dir_all(dir.path()).unwrap();
        let estate = Arc::new(FakeEstate { drawers: Mutex::new(drawers), ..Default::default() });
        let coordinator = CommunityReviewCoordinator::new(estate.clone(), dir.path().to_path_buf(), Arc::new(|| NOW));
        Self { _dir: dir, estate, coordinator }
    }
    pub fn session(&self, kind: ReviewKind, u: &CommunityReviewUnlock) -> Value {
        self.coordinator.review_session(kind, u)["structuredContent"]["session"].clone()
    }
}
