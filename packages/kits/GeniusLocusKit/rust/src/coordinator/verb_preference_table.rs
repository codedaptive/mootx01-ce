//! `EstateCoordinator::verb_preference_table`: The preferences table of `handle` for a verb: a
//! stale handle fails as every verb's estate lookup does (`estate_for_verb`).

use super::*;

impl EstateCoordinator {
    /// The preferences table of `handle` for a verb: a stale handle fails as
    /// every verb's estate lookup does (`estate_for_verb`).
    pub(super) fn verb_preference_table(
        &self,
        handle: &EstateHandle,
    ) -> Result<crate::estate_preference_table::EstatePreferenceTable, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        self.preference_table(handle).map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
            verb: "preferenceTable".to_string(),
            reason: e.to_string(),
        }))
    }
}
