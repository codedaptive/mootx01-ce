//! `EstateCoordinator::count_status_drawers`: The drawer counts the estate status reports (active,
//! subject-eligible, subject-bearing over the visible drawers), by COUNT; no drawer row is read.

use super::*;

impl EstateCoordinator {
    /// The drawer counts the estate status reports (active, subject-eligible,
    /// subject-bearing over the visible drawers), by COUNT; no drawer row is
    /// read. Delegates to `Estate::count_status_drawers`.
    pub fn count_status_drawers(
        &self,
        handle: &EstateHandle,
    ) -> Result<locus_kit::status_counts::DrawerStatusCounts, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .count_status_drawers()
            .map_err(|e| remap("countStatusDrawers", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
