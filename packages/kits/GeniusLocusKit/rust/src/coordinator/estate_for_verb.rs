//! `EstateCoordinator::estate_for_verb`.

use super::*;

impl EstateCoordinator {
    // Internal: resolve to an estate, mapping the not-open case into the
    // verb-dispatch error domain.
    //
    // Quiesce gate: quiesced and draining estates reject all
    // verb calls so the admin-plane quiesce→drain→close sequence is enforced at
    // the substrate boundary. VerbDispatchError::EstateQuiesced is the fail-closed
    // response.
    //
    // A handle absent from mount_states is treated as Mounted so existing callers are
    // not broken by a missing-map entry. The not-open check runs after the quiesce
    // gate so a quiesced estate produces EstateQuiesced, not EstateNotOpen.
    pub(crate) fn estate_for_verb(&self, handle: &EstateHandle) -> Result<&Estate, VerbDispatchError> {
        match self.mount_states.get(handle) {
            Some(EstateMountState::Quiesced) | Some(EstateMountState::Draining) => {
                return Err(VerbDispatchError::EstateQuiesced {
                    estate_uuid: handle.estate_uuid,
                });
            }
            Some(EstateMountState::Mounted)
            | Some(EstateMountState::Unmounted)
            | None => {
                // Mounted is the expected fast path.
                // Unmounted and None: let the registry check below surface
                // EstateNotOpen if the handle is truly stale.
            }
        }
        self.registry
            .get(handle)
            .ok_or(VerbDispatchError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            })
    }
}
