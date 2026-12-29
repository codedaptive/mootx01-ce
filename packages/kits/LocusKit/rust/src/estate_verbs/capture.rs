// One function of 204 lines (Estate::capture); it stays whole under the small-files conversion's no-logic-change rule.

use crate::default_wings::DEFAULT_WING_NAME;
use crate::drawer::Drawer;
use crate::drawer_operational::DrawerFeatureFlags;
use crate::drawer_store::{
    subject_length, CaptureRequest, SUBJECT_LENGTH_CONTRACT, SUBJECT_PIPELINE_AI_V1,
};
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::CaptureFrame;
use crate::telemetry::epoch_ms_to_secs;
use intellectus_lib::{report, EventKind, StatSample};
use uuid::Uuid;
use substrate_kernel::bit_field;
use super::is_hidden_adjective;

impl Estate {
    // -----------------------------------------------------------------------
    // capture
    // -----------------------------------------------------------------------

    /// File a new drawer into the estate.
    ///
    /// Translates every `CaptureFrame` slot except `capture_date` into a
    /// prepared drawer and passes predecessor and lineage intent to
    /// `DrawerStore::add_drawer_with_metadata`. `capture_date` is read only by
    /// `capture_batch`; this verb files the drawer at `now` (`filed_at`).
    /// Implicit selection matches a live head (state < 3: active, pending or
    /// contested), skipping accepted. Active and contested supersede; pending
    /// refuses through the state gate without source writes. `frame.prior_id`
    /// overrides selection and also admits accepted; an omitted lineage is
    /// inherited, and a conflicting explicit lineage is `InvalidContent`.
    /// Missing named predecessors return `DrawerNotFound`.
    /// Successor/genesis, directed supersedes tunnel and predecessor flip/audit
    /// commit in ONE source transaction. With neither lineage nor named
    /// predecessor, a fresh lineage UUID is stamped (spec § 5.10).
    /// Capture telemetry reports the epoch-millisecond `now` clock in epoch
    /// seconds.
    ///
    /// # Bitmap assembly
    ///
    /// Operational bitmap (cookbook §2.4 v0.6 layout):
    ///   - bits 0–5:   `capture_channel` (contiguous raw 0..5)
    ///   - bits 6–11:  `content_kind`    (contiguous raw 0..7)
    ///   - bits 12–23: `feature_flags`   (DrawerFeatureFlags bitset, pre-shifted)
    ///
    /// Adjective bitmap:
    ///   - bits 0–5:  state — default 0 (`Active`)
    ///   - bits 6–11: adjective_sensitivity (scale-gapped raw 0/16/32/48,
    ///     packed via `bit_field::write_field` into bits 6–11)
    ///
    /// Per `drawer_operational.rs` / spec § 5.6 and § 5.5.
    ///
    /// # Errors
    ///
    /// Returns `LocusKitError::InvalidContent` when any of `frame.content`,
    /// `frame.room`, `frame.lattice_anchor.udc_code`, `frame.added_by`, or
    /// `frame.embedding_model_id` is empty. The UDC requirement is
    /// invariant I-5.
    pub fn capture(&self, frame: CaptureFrame, now: i64) -> Result<Drawer, LocusKitError> {
        // Validate all required fields per spec I-5 and the capture contract.
        if frame.content.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "content must not be empty".to_string(),
            ));
        }
        if frame.room.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "room must not be empty".to_string(),
            ));
        }
        if frame.lattice_anchor.udc_code.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "latticeAnchor.udcCode must not be empty (spec I-5)".to_string(),
            ));
        }
        if frame.added_by.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "addedBy must not be empty".to_string(),
            ));
        }
        if frame.embedding_model_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "embeddingModelID must not be empty".to_string(),
            ));
        }
        // Subject length contract (SPEC B-18) checked at the frame boundary
        // so the error surfaces before any row exists. Empty-string subjects
        // are rejected the same way — a caller with no subject passes None
        // (subject debt, B-21), never "". Count is grapheme clusters, the
        // same unit Swift's String.count returns.
        if let Some(ref subject) = frame.subject {
            let n = subject_length(subject);
            if n == 0 || n > SUBJECT_LENGTH_CONTRACT {
                return Err(LocusKitError::InvalidContent(format!(
                    "subject must be 1–{SUBJECT_LENGTH_CONTRACT} characters (got {n}); \
                     omit it entirely to file as subject debt"
                )));
            }
        }

        // Operational bitmap assembly (cookbook §2.4 v0.6 layout):
        //   bits 0–5   capture_channel (contiguous raw 0..5)
        //   bits 6–11  content_kind    (contiguous raw 0..7)
        //   bits 12–23 feature_flags   (DrawerFeatureFlags bitset)
        //   bit  30    is_vault_class  (vault import)
        // Per `drawer_operational.rs` / spec § 5.6.
        //
        // DrawerFeatureFlags constants are pre-shifted (e.g. HAS_LINKS = 1<<15),
        // so the merge is a direct OR masked to CAPTURE_MASK: FIELD_MASK
        // (0xFFF000) plus the vault-class bit 30. The derived bits 26-29 never
        // come from a frame.
        let op_bitmap = bit_field::write_field(
            frame.kind.raw_value(),
            bit_field::write_field(frame.channel.raw_value(), 0, 0, 6),
            6,
            6,
        ) | (frame.feature_flags & DrawerFeatureFlags::CAPTURE_MASK);

        // Adjective bitmap assembly (cookbook §2.3 v0.6 layout):
        //   bits 0–5   state                 (default 0 = Active)
        //   bits 6–11  adjective_sensitivity (scale-gapped raw 0/16/32/48)
        //   bits 12–17 exportability         (scale-gapped raw 0 = Private, 32 = Public)
        //   bits 18–23 trust                 (default 0 = Verbatim)
        // Sensitivity and exportability both use scale-gapped raw values;
        // each is written into its 6-bit window via write_field, which
        // masks the value to the window width before placing it.
        // Per adjectives.rs / cookbook §2.3.
        let adj_bitmap = bit_field::write_field(
            frame.exportability.raw_value(),
            bit_field::write_field(frame.sensitivity.raw_value(), 0, 6, 6),
            12,
            6,
        );

        // Provenance bitmap assembly (cookbook §2.5 layout):
        //   bits 0–5   source_type           (SourceType raw)
        //   bits 6–11  channel               (provenance Channel raw)
        //   bits 18–23 confirmation          (Confirmation raw)
        //   bits 24–29 confidence            (Confidence raw, scale-gapped)
        //   bits 30–35 sensitivity           (provenance Sensitivity raw)
        // confirmation and confidence default to raw 0 (Unconfirmed / Null),
        // so a caller that omits them gets zero in both slots; a daemon capturing
        // with known review status or a known confidence band records it at
        // birth. The remaining provenance slots (capture_channel mirror,
        // enrichment_status) are populated by downstream daemons or held at zero
        // by default.
        let provenance_bitmap = bit_field::write_field(
            frame.provenance_sensitivity.raw_value(),
            bit_field::write_field(
                frame.confidence.raw_value(),
                bit_field::write_field(
                    frame.confirmation.raw_value(),
                    bit_field::write_field(
                        frame.provenance_channel.raw_value(),
                        bit_field::write_field(frame.source_type.raw_value(), 0, 0, 6),
                        6,
                        6,
                    ),
                    18,
                    6,
                ),
                24,
                6,
            ),
            30,
            6,
        );

        // resolve wing/room display names to node IDs via
        // NodeStore's create-on-demand resolution. The root must exist
        // (seeded at provision time); wing and room nodes are created
        // if absent, returned if already present.
        let wing_name = frame
            .wing
            .clone()
            .unwrap_or_else(|| DEFAULT_WING_NAME.to_string());
        let room_name = frame.room.clone();

        let node_store = self.node_store.as_ref().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "capture: NodeStore not available — estate not fully initialized".to_string(),
            )
        })?;
        let root = node_store.root_node()?.ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "capture: estate root node not found — estate not provisioned".to_string(),
            )
        })?;
        let wing_node = node_store.create_node(&wing_name, root.id, now)?;
        let room_node = node_store.create_node(&room_name, wing_node.id, now)?;
        // Chest placement (ADR-026, spec § 12): the room itself until it has
        // been re-binned, then the chest the content key selects.
        let parent_node_id = node_store.placement_parent(
            room_node.id, &frame.content, is_hidden_adjective(frame.sensitivity))?;

        // Stamp a lineage id: use the caller's if provided, otherwise fresh.
        let lineage_id = frame.lineage_id.unwrap_or_else(Uuid::new_v4);

        let drawer_id = crate::drawer_id_mint::mint_drawer_id();
        let mut drawer = Drawer::new(
            drawer_id,
            frame.content,
            parent_node_id.to_string(),
            frame.added_by,
            now,
            frame.embedding_model_id,
        );
        drawer.adjective_bitmap = adj_bitmap;
        drawer.operational_bitmap = op_bitmap;
        drawer.provenance = provenance_bitmap;
        drawer.lineage_id = lineage_id;
        drawer.udc_code = frame.lattice_anchor.udc_code;
        drawer.udc_facets = frame.lattice_anchor.udc_facets;
        drawer.wikidata_qid = frame.lattice_anchor.wikidata_qid;
        drawer.wikidata_qids_secondary = frame.lattice_anchor.wikidata_qids_secondary;
        // Two-clock ingest: caller-supplied event time for bulk historical
        // ingestion; streaming capture defaults to now. Resolves eagerly:
        // CaptureFrame.event_time is Option (legitimately optional input
        // frame), but Drawer.event_time is non-optional — fold here.
        drawer.event_time = frame.event_time.unwrap_or(now);
        // Subject trio at birth (SPEC § 14). The producer at the capture
        // boundary is the calling AI, so the pipeline version is ai-v1; a
        // None frame subject leaves the whole trio NULL (debt, B-21).
        if let Some(subject) = frame.subject {
            drawer.subject = Some(subject);
            drawer.subject_pipeline_version = Some(SUBJECT_PIPELINE_AI_V1.to_string());
            drawer.subject_at = Some(now);
        }

        // New captures start with bit 27 clear: the span-encode duty picks
        // them up through span_index_debt_batch.

        // add_drawer_with_metadata maintains the per-container OR aggregate
        // (spec § 11.5 Option B) inside the DrawerStore implementation — no
        // separate or_in_container_fingerprint call is needed or correct here.
        // Native stores fold coverage after the source transaction commits, so
        // a coverage error surfacing here does not roll the captured source
        // writes back. The clear-side (withdraw / bit-off) is intentionally a
        // no-op.
        let mut request = CaptureRequest::new(drawer);
        request.prior_id = frame.prior_id;
        request.lineage_id = frame.lineage_id;
        let drawer = self.store.add_drawer_with_metadata(&request, now)?;
        // The Merkle rollup is NOT done inline here — doing it per drawer
        // is O(room) per write → O(N²) for a bulk import and pegs the CPU on the
        // write path. The rollup is deferred and rides the estate's QueueKit work
        // queue: streaming captures (capture_with_mode Regular) enqueue an encode
        // job, and the encode drain worker rolls up the touched rooms off-path
        // (coalesced); bulk-import paths defer to the O(N) full-tree pass in
        // `reindex_missing` (rollup_all_merkle_roots). Same mechanism as encode.
        // Emit a Capture event for the new drawer. NounType::Drawer = 0 is
        // wire-stable, matching the Swift NounType raw value. The report!() macro
        // is a no-op when no sink is installed, so this is zero-cost in stdio/test mode.
        report!(StatSample::event(
            EventKind::Capture,
            0i64,
            drawer.id.clone(),
            self.estate_uuid().to_string(),
            epoch_ms_to_secs(now),
        ));
        Ok(drawer)
    }
}
