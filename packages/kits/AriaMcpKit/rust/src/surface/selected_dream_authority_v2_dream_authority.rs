//! `SelectedDreamAuthority`'s `V2DreamAuthority` impl: admits the default estate and bounds the cycle clock.

use super::*;

impl crate::v2::dream::V2DreamAuthority for SelectedDreamAuthority<'_> {
    fn admit(
        &self,
        requested: Option<Uuid>,
        requested_now: Option<i64>,
    ) -> Result<crate::v2::dream::V2DreamAdmission, crate::v2::dream::V2DreamAuthorityError> {
        let estate = &self.registry.default;
        if requested.is_some_and(|id| id != estate.estate_id) {
            return Err(crate::v2::dream::V2DreamAuthorityError::Unavailable);
        }
        // Resolve effective cycle clock.  A caller-proposed instant is admitted
        // when it falls within 24 hours of the authority clock; a further-future
        // value would advance pruneRecallTraces beyond the safe 30-day horizon.
        let effective_now = if let Some(proposed) = requested_now {
            let ceiling_millis = self.now_millis + 24 * 3600 * 1_000;
            if proposed > ceiling_millis {
                return Err(crate::v2::dream::V2DreamAuthorityError::InvalidArgument(
                    "Argument 'now' must not be more than 24 hours in the future.".to_owned(),
                ));
            }
            proposed
        } else {
            self.now_millis
        };
        Ok(crate::v2::dream::V2DreamAdmission {
            estate_id: estate.estate_id,
            estate_handle: estate.handle.clone(),
            caller_binding: self.registry.server_identity.clone(),
            authorization_generation: "selected-v2-public".to_owned(),
            now_millis: effective_now,
            session_id: crate::v2::dream::mint_session_id(),
        })
    }
    fn revalidate(&self, admission: &crate::v2::dream::V2DreamAdmission) -> Result<(), ()> {
        (admission.estate_id == self.registry.default.estate_id).then_some(()).ok_or(())
    }
}
