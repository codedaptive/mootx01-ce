use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::ProposeFrame;
use uuid::Uuid;
use substrate_kernel::bit_field;

impl Estate {
    // MARK: - propose

    /// Create a proposal targeting a row in the estate.
    ///
    /// Validates that the target drawer exists, assembles `operational_bitmap`
    /// from `ProposeFrame.kind` (bits 0–5), `ProposalTargetObjectType::Drawer`
    /// (bits 6–11, raw 0), and the three provenance axes `frame.confirmation`
    /// (bits 12–17), `frame.generated_by` (bits 18–23), and `frame.confidence`
    /// (bits 24–29), sets `adjective_bitmap` state to `State::Pending` (raw 1)
    /// at bits 0–5, derives `candidate_state` and `lattice_anchor` from the target
    /// drawer, then calls `DrawerStore::add_proposal`. Per cookbook §§2.4, 10.7.
    ///
    /// - `frame.target` must be non-empty (`LocusKitError::InvalidContent`
    ///   otherwise) and must identify an existing drawer (`LocusKitError::DrawerNotFound`
    ///   otherwise).
    /// - `now` is epoch milliseconds, stored as TEXT ISO8601 in the proposals table.
    pub fn propose(
        &self,
        frame: ProposeFrame,
        now: i64,
    ) -> Result<crate::proposal::Proposal, LocusKitError> {
        if frame.target.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "propose target must not be empty".to_string(),
            ));
        }
        let target_drawer = self
            .store
            .get_drawer(&frame.target)?
            .ok_or_else(|| LocusKitError::DrawerNotFound { id: frame.target.clone() })?;

        // Operational bitmap, five typed axes per cookbook §2.4, each packed into
        // its own 6-bit window via the conformance-gated bit_field::write_field:
        //   bits 0–5   ProposalKind             = frame.kind
        //   bits 6–11  ProposalTargetObjectType = Drawer (propose targets a drawer)
        //   bits 12–17 ProposalConfirmationSource = frame.confirmation
        //   bits 18–23 ProposalGeneratedByClass   = frame.generated_by
        //   bits 24–29 ProposalConfidenceBucket   = frame.confidence
        // The three provenance axes default (Human / DreamingDaemon / Null) to
        // their raw-0 values, so a frame that leaves them unset yields a bitmap
        // with those windows zero. The read accessors in
        // proposal_operational.rs (confirmation_source / generated_by_class /
        // confidence_bucket) decode these exact positions.
        // bit_field::write_field(value, into_bitmap, shift, width).
        let mut op_bitmap = bit_field::write_field(frame.kind.raw_value(), 0i64, 0, 6);
        op_bitmap = bit_field::write_field(
            crate::proposal_operational::ProposalTargetObjectType::Drawer.raw_value(),
            op_bitmap,
            6,
            6,
        );
        op_bitmap = bit_field::write_field(frame.confirmation.raw_value(), op_bitmap, 12, 6);
        op_bitmap = bit_field::write_field(frame.generated_by.raw_value(), op_bitmap, 18, 6);
        op_bitmap = bit_field::write_field(frame.confidence.raw_value(), op_bitmap, 24, 6);

        // Adjective bitmap: state .pending at bits 0–5, raw value 1.
        // bit_field::write_field(value, into_bitmap, shift, width).
        let adj_bitmap = bit_field::write_field(
            crate::adjectives::State::Pending as i64,
            0i64,
            0,
            6,
        );
        // Sensitivity inheritance (§D.2): stamp proposal's adjective sensitivity
        // in bits 6–11 with the target drawer's sensitivity tier. A proposal IS a
        // derived artifact of its target — it must never be less sensitive than what
        // it acts on.
        let adj_bitmap = bit_field::write_field(
            target_drawer.adjective_sensitivity().raw_value(),
            adj_bitmap,
            6,
            6,
        );

        // Candidate state derives from the target drawer's current adjective_bitmap —
        // the accept path applies this to the target if confirmed.
        let candidate_state = target_drawer.adjective_bitmap;

        // Lattice anchor derives from the target drawer's four anchor fields.
        let lattice_anchor = crate::estate_types::LatticeAnchor {
            udc_code: target_drawer.udc_code.clone(),
            udc_facets: target_drawer.udc_facets.clone(),
            wikidata_qid: target_drawer.wikidata_qid.clone(),
            wikidata_qids_secondary: target_drawer.wikidata_qids_secondary.clone(),
        };

        let proposal = crate::proposal::Proposal {
            id: Uuid::new_v4().to_string(),
            target_row_id: frame.target,
            justification: frame.justification,
            candidate_state,
            lattice_anchor,
            adjective_bitmap: adj_bitmap,
            operational_bitmap: op_bitmap,
            provenance_bitmap: 0,
            filed_at: now,
        };
        self.store.add_proposal(&proposal)?;
        Ok(proposal)
    }
}
