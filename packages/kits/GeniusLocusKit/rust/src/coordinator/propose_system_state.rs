//! `EstateCoordinator::propose_system_state`: file a proposal about a
//! system-state key (an audit-integrity or drift key, not a drawer). Twin of
//! Swift `GeniusLocusKit.proposeSystemState(_:_:now:)`.

use locus_kit::adjectives::State;
use locus_kit::error::LocusKitError;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::proposal::Proposal;
use locus_kit::proposal_operational::{
    compose_operational, ProposalConfidenceBucket, ProposalGeneratedByClass,
    ProposalTargetObjectType,
};
use substrate_kernel::bit_field;

use super::{map_brain_kind_to_substrate, remap, uuid_to_str, EstateCoordinator, EstateHandle, VerbDispatchError};
use crate::verbs::SystemStateProposeFrame;

/// Error-domain verb name, shared with the Swift twin's remap.
const VERB: &str = "proposeSystemState";

impl EstateCoordinator {
    /// File `frame` as a pending proposal straight into the estate's drawer
    /// store. `Estate::propose` is not used because it refuses any target that
    /// is not a drawer; no drawer is looked up, created or changed here.
    ///
    /// - B1: gated like `propose` (recall generation bumped, then a quiesced
    ///   or draining estate is refused); nothing is written when refused.
    /// - B2: a stale handle is `EstateNotOpen`.
    /// - B3: an empty `id` or `target` is `InvalidContent`, remapped.
    /// - B4: the row is anchored at UDC `"005"`, state `Pending`, operational
    ///   axes (mapped kind, `SystemState`, confirmation `Human`,
    ///   `DreamingDaemon`, `High`), `filed_at = now`; no clock is read.
    /// - B5: a duplicate id is the store's error, remapped; the first row stays.
    ///
    /// # Errors
    /// `VerbDispatchError::EstateQuiesced`, `VerbDispatchError::EstateNotOpen`,
    /// or `VerbDispatchError::Verb` for B3 and B5.
    pub fn propose_system_state(
        &self,
        handle: &EstateHandle,
        frame: SystemStateProposeFrame,
        now: i64,
    ) -> Result<Proposal, VerbDispatchError> {
        self.bump_recall_generation(handle);
        self.estate_for_verb(handle)?;
        let estate_id = uuid_to_str(&handle.estate_uuid);
        let remapped = |e: LocusKitError| -> VerbDispatchError { remap(VERB, &estate_id, e).into() };
        if frame.id.is_empty() || frame.target.is_empty() {
            return Err(remapped(LocusKitError::InvalidContent(
                "propose_system_state id and target must not be empty".to_string(),
            )));
        }
        let store = self
            .recall_stores
            .get(handle)
            .ok_or(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let mut proposal = Proposal::new(frame.id, frame.target, LatticeAnchor::udc("005"), now);
        proposal.justification = frame.justification;
        proposal.adjective_bitmap = bit_field::write_field(State::Pending as i64, 0, 0, 6);
        proposal.operational_bitmap = compose_operational(
            map_brain_kind_to_substrate(&frame.kind),
            ProposalTargetObjectType::SystemState,
            ProposalGeneratedByClass::DreamingDaemon,
            ProposalConfidenceBucket::High,
        );
        store.add_proposal(&proposal).map_err(remapped)?;
        Ok(proposal)
    }
}
