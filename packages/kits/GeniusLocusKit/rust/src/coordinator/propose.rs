//! `EstateCoordinator::propose`: Create a proposal targeting a row in the estate addressed by
//! `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - propose

    /// Create a proposal targeting a row in the estate addressed by `handle`.
    ///
    /// Maps the GLK-level `ProposeFrame` (Brain-layer frame with String-based
    /// `ProposalKind`) to the LocusKit-level `ProposeFrame` (Int-based substrate
    /// axis via `mapBrainKindToSubstrate`), then delegates to
    /// `locus_kit::Estate::propose`. Validates the handle first so a stale handle
    /// raises `EstateNotOpen` uniformly. Per cookbook §10.7.
    ///
    /// `now` is explicit per the Rust substrate's determinism convention.
    pub fn propose(
        &self,
        handle: &EstateHandle,
        frame: crate::verbs::frames::ProposeFrame,
        now: i64,
    ) -> Result<locus_kit::proposal::Proposal, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        let locus_kind = map_brain_kind_to_substrate(&frame.kind);
        // The GLK Brain-layer ProposeFrame is a distinct type that carries a
        // String routing kind, not the substrate's three provenance axes, so this
        // boundary stamps their established defaults (Human / DreamingDaemon /
        // Null) — the raw-0 values the LocusKit propose verb applies for an unset
        // frame — keeping the operational bitmap byte-identical at the boundary.
        let locus_frame = LocusProposeFrame {
            target: frame.target,
            kind: locus_kind,
            justification: frame.justification,
            confirmation: locus_kit::proposal_operational::ProposalConfirmationSource::Human,
            generated_by: locus_kit::proposal_operational::ProposalGeneratedByClass::DreamingDaemon,
            confidence: locus_kit::proposal_operational::ProposalConfidenceBucket::Null,
        };
        estate.propose(locus_frame, now).map_err(|e| remap("propose", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
