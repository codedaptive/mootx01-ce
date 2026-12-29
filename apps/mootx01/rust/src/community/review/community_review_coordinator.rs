//! `CommunityReviewCoordinator`: the review's estate, layout directory, clock
//! and serial lock, and the two steps the endpoints share (taking the lock,
//! reading the admitted drawers; dashboard and complete read none). Each
//! endpoint is its own `impl` file beside this one.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use locus_kit::drawer::Drawer;

use super::community_review_estate::CommunityReviewEstate;
use super::community_review_unlock::CommunityReviewUnlock;

/// Serves the review endpoints. Every endpoint holds one lock across its whole
/// call, estate read and sidecar read-modify-write included, so Rust runs each
/// call to the end before the next starts.
pub struct CommunityReviewCoordinator {
    pub(super) estate: Arc<dyn CommunityReviewEstate>,
    pub(super) layout_dir: PathBuf,
    pub(super) clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    serial: Mutex<()>,
}

impl CommunityReviewCoordinator {
    /// `layout_dir` holds `review-state.json`; `clock` gives now in epoch
    /// milliseconds.
    pub fn new(
        estate: Arc<dyn CommunityReviewEstate>,
        layout_dir: PathBuf,
        clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        Self { estate, layout_dir, clock, serial: Mutex::new(()) }
    }

    /// The drawers `unlock` admits, or `None` when the estate is absent or
    /// unreadable.
    pub(super) fn admitted_drawers(&self, unlock: &CommunityReviewUnlock) -> Option<Vec<Drawer>> {
        self.admitted_and_hidden_drawers(unlock).map(|(drawers, _)| drawers)
    }

    pub(super) fn serialise(&self) -> MutexGuard<'_, ()> {
        self.serial.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)] #[path = "community_review_coordinator_tests.rs"] mod tests;
