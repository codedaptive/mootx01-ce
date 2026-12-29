//! `EstateCoordinator::accept_kg_fact`: Accept a provisional extracted fact: clear `is_provisional`
//! through `DrawerStore::accept_kg_fact`, which records the accept in the audit log.

use super::*;

impl EstateCoordinator {
    // MARK: - accept_kg_fact / decline_kg_fact (contract 2.0.0 C17)

    /// Accept a provisional extracted fact: clear `is_provisional` through
    /// `DrawerStore::accept_kg_fact`, which records the accept in the audit
    /// log. The fact stays in recall exactly as before; only its review state
    /// changes. Shares `withdraw_kg_fact`'s sensitivity ceiling.
    pub fn accept_kg_fact(&self, handle: &EstateHandle, id: &str, changed_by: &str, now: i64) -> Result<(), VerbDispatchError> {
        let estate = self.reviewable_fact(handle, id, "acceptKGFact")?;
        estate
            .accept_kg_fact(id, changed_by, now)
            .map_err(|e| VerbDispatchError::from(remap("acceptKGFact", "", e)))
    }
}
