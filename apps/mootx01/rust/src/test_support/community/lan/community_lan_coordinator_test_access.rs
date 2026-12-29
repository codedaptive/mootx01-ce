//! `CommunityLanCoordinatorTestAccess`: the coordinator's refresh refusal
//! switch for tests outside the crate. The method is crate-private on the
//! coordinator; this trait has the same name, so a test body calls
//! `coordinator.enable_policy_forbids_refresh()` with the trait in scope.

use crate::community::lan::CommunityLanCoordinator;

pub trait CommunityLanCoordinatorTestAccess {
    /// Makes every later refresh `refused{lan-policy-forbidden}`.
    fn enable_policy_forbids_refresh(&self);
}

impl CommunityLanCoordinatorTestAccess for CommunityLanCoordinator {
    fn enable_policy_forbids_refresh(&self) {
        CommunityLanCoordinator::enable_policy_forbids_refresh(self)
    }
}
