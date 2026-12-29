//! `EstateCoordinator::set_recall_settings`: Install `settings` in memory, without persisting them:
//! tests, and hosts that hold no estate.

use super::*;

impl EstateCoordinator {
    /// Install `settings` in memory, without persisting them: tests, and
    /// hosts that hold no estate.
    pub fn set_recall_settings(&mut self, settings: crate::recall_settings::RecallSettings) {
        self.recall_settings = settings;
    }
}
