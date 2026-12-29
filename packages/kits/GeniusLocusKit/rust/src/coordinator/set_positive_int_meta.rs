//! `EstateCoordinator::set_positive_int_meta`: Plain-text integer manifest write shared by the two
//! encoder keys.

use super::*;

impl EstateCoordinator {
    /// Plain-text integer manifest write shared by the two encoder keys.
    pub(super) fn set_positive_int_meta(
        &self,
        handle: &EstateHandle,
        key: &str,
        value: usize,
        verb: &str,
    ) -> Result<(), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate.set_meta(key, &value.to_string()).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: verb.to_string(),
                reason: format!("{verb} set_meta failed: {e}"),
            })
        })
    }
}
