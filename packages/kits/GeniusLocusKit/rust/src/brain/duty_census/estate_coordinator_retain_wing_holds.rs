use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// Keep only the held wing-lexicon refusals whose wing is still owed at the revision the hold was taken at.
    pub(crate) fn retain_wing_refusal_holds(&self, handle: &EstateHandle, owed: &[(String, String)]) {
        if self.estate_for(handle).is_err() { return; }
        let mut map = self.duty_census.borrow_mut();
        let Some(census) = map.get_mut(handle) else { return };
        census.held_wing_refusals.retain(|wing, (revision, _)| owed.iter()
            .any(|(owed_wing, owed_revision)| owed_wing == wing && owed_revision == revision));
    }
}
