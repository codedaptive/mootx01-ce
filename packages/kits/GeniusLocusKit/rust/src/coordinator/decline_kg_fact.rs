//! `EstateCoordinator::decline_kg_fact`: Decline a provisional extracted fact: retire it through
//! the retire path (`DrawerStore::withdraw_kg_fact`, state withdrawn), recording the decline as the
//! audit reason `"declined"`, or `"declined: <note>"` when the reviewer gave a note.

use super::*;

impl EstateCoordinator {
    /// Decline a provisional extracted fact: retire it through the retire path
    /// (`DrawerStore::withdraw_kg_fact`, state withdrawn), recording the
    /// decline as the audit reason `"declined"`, or `"declined: <note>"` when
    /// the reviewer gave a note. The provisional bit stays set, so the retired
    /// row still shows it was never accepted.
    pub fn decline_kg_fact(
        &self, handle: &EstateHandle, id: &str, changed_by: &str, note: Option<&str>, now: i64,
    ) -> Result<(), VerbDispatchError> {
        let estate = self.reviewable_fact(handle, id, "declineKGFact")?;
        estate
            .withdraw_kg_fact(id, changed_by, Some(&Self::decline_reason(note)), now)
            .map_err(|e| VerbDispatchError::from(remap("declineKGFact", "", e)))
    }
}
