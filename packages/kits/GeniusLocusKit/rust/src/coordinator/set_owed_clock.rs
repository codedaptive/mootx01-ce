//! `EstateCoordinator::set_owed_clock`: Replaces the clock the owed-count cache ages against (tests
//! only).

use super::*;

impl EstateCoordinator {
    /// Replaces the clock the owed-count cache ages against (tests only).
    #[doc(hidden)]
    pub fn set_owed_clock(&mut self, clock: Box<dyn Fn() -> std::time::Instant + Send>) {
        self.owed_clock = clock;
    }
}
