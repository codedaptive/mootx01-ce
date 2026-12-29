//! `EstateCoordinator::withdraw`: Withdraw a drawer — move its `State` axis to `withdrawn`.

use super::*;

impl EstateCoordinator {
    // MARK: - withdraw

    /// Withdraw a drawer — move its `State` axis to `withdrawn`.
    pub fn withdraw(
        &self,
        handle: &EstateHandle,
        row_id: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        let previous = estate.drawer_by_id(row_id)
            .map_err(|e| remap("withdraw", &uuid_to_str(&handle.estate_uuid), e))?;
        estate.withdraw(row_id, reason, now)
            .map_err(|e| remap("withdraw", &uuid_to_str(&handle.estate_uuid), e))?;
        let current = estate.drawer_by_id(row_id)
            .map_err(|e| remap("withdraw", &uuid_to_str(&handle.estate_uuid), e))?;
        self.fold_derived_source_mutation(handle, previous.as_ref(), current.as_ref(), now)
    }
}
