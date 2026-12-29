// estate_branch_capture_frame.rs — EstateBranch::capture_frame_from, the
// rebuild of a capture frame from a stored row for every branch copy.

use locus_kit::drawer::Drawer;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use locus_kit::provenance::Sensitivity;

use super::EstateBranch;

impl EstateBranch {
    /// Rebuild a `CaptureFrame` from a stored row, preserving all
    /// security-relevant, placement-relevant, and lifecycle-relevant fields:
    /// content, capture channel, room, wing (wing organization grant/federation
    /// boundary), lattice anchor, author, embedding model, adjective
    /// sensitivity, content kind, the full provenance bitmap
    /// (source_type, channel, provenance_sensitivity, confirmation,
    /// confidence), event_time, feature_flags, and exportability.
    ///
    /// `wing_name` is the resolved display name of the drawer's grandparent
    /// wing node. `None` falls through to the default wing "Agentic Memory",
    /// which is where a row lands when the node-tree walk cannot resolve its wing.
    /// `room_name` is the resolved display name of the drawer's parent room
    /// node; the drawer stores node ids, not wing or room strings. Callers
    /// resolve both from the source estate's NodeStore via `resolve_node_names`.
    ///
    /// `lineageID` is intentionally NOT preserved — branch promotion is
    /// copy semantics, not move semantics; a new lineage prevents
    /// unintended supersession cascades across estate boundaries.
    pub(super) fn capture_frame_from(row: &Drawer, wing_name: Option<&str>, room_name: &str) -> CaptureFrame {
        let mut frame = CaptureFrame::new(
            row.content.clone(),
            row.capture_channel(),
            room_name,
            LatticeAnchor::new(
                row.udc_code.clone(),
                row.udc_facets.clone(),
                row.wikidata_qid.clone(),
                row.wikidata_qids_secondary.clone(),
            ),
            row.added_by.clone(),
            row.embedding_model_id.clone(),
        );
        // Operational: sensitivity, kind already decoded from operational/adjective bitmaps.
        frame.sensitivity = row.adjective_sensitivity();
        frame.kind = row.content_kind();
        // Provenance bitmap axes — preserve original capture context so a
        // promoted/merged/derived row reflects who captured it and how,
        // not the branch-promotion agent's identity.
        frame.source_type = row.source_type();
        frame.provenance_channel = row.channel();
        // Capture sensitivity decodes fail-closed: an undeclared stored raw
        // is copied as Secret, never relaxed to Normal by the neutral decode.
        frame.provenance_sensitivity = Sensitivity::from_provenance_fail_closed(row.provenance);
        frame.confirmation = row.confirmation();
        frame.confidence = row.confidence();
        // Temporal: preserve original event_time so temporal recall accuracy
        // is not reset to branch-promotion time for historical ingests.
        // event_time is epoch milliseconds in both Drawer and CaptureFrame
        // (LocusKit drawer.rs, the same unit as filed_at).
        frame.event_time = Some(row.event_time);
        // Subject carries over: promotion copies identical content, so the
        // source drawer's subject stays true. The capture verb restamps
        // pipeline/at (a carried subject re-enters as a fresh assertion);
        // a source without one stays debt.
        frame.subject = row.subject.clone();
        // Feature flags (is_keystone, has_links etc.) and the vault-class bit 30
        // must survive branch round-trips: a copy of a vault drawer stays
        // vault-class (LOCUSKIT_SPEC § bit 30). `capture_feature_flags` is the
        // feature region plus bit 30, which the capture seam keeps.
        frame.feature_flags = row.capture_feature_flags();
        // Exportability: born-public drawers must remain public after
        // branch promotion; born-private must remain private.
        frame.exportability = row.exportability();
        // Wing: the grant/federation boundary. None falls through to
        // DEFAULT_WING_NAME in estate_verbs; non-default-wing rows land in their wing.
        frame.wing = wing_name.map(|w| w.to_owned());
        frame
    }
}
