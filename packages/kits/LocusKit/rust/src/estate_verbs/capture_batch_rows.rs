use crate::default_wings::DEFAULT_WING_NAME;
use crate::drawer::Drawer;
use crate::drawer_operational::DrawerFeatureFlags;
use crate::drawer_store::{CaptureRequest, SUBJECT_PIPELINE_AI_V1};
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::CaptureFrame;
use uuid::Uuid;
use substrate_kernel::bit_field;
use super::is_hidden_adjective;

impl Estate {
    /// The per-frame body of `capture_batch`: place and store each drawer of
    /// frames `capture_batch` has already validated.
    pub(super) fn capture_batch_rows(
        &self,
        frames: Vec<CaptureFrame>,
        now: i64,
        node_store: &crate::node_store::NodeStore,
        root: &crate::node::Node,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let mut requests = Vec::with_capacity(frames.len());
        // Node cache: avoids N redundant create_node round-trips for frames that
        // share a wing/room (common in bulk import where all content lands in one
        // room). Key = "wingName\0roomName" (null separator avoids collision).
        let mut room_node_cache: std::collections::HashMap<String, crate::node::Node> =
            std::collections::HashMap::new();

        for frame in frames {
            // Bitmap assembly (same layout as capture verb, spec §§ 5.6 / 2.3 / 2.5).
            let op_bitmap = bit_field::write_field(
                frame.kind.raw_value(),
                bit_field::write_field(frame.channel.raw_value(), 0, 0, 6),
                6,
                6,
            ) | (frame.feature_flags & DrawerFeatureFlags::CAPTURE_MASK);

            let adj_bitmap = bit_field::write_field(
                frame.exportability.raw_value(),
                bit_field::write_field(frame.sensitivity.raw_value(), 0, 6, 6),
                12,
                6,
            );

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

            // Resolve wing/room nodes; create_node is create-on-demand (idempotent).
            let wing_name = frame
                .wing
                .clone()
                .unwrap_or_else(|| DEFAULT_WING_NAME.to_string());
            let room_name = frame.room.clone();
            let cache_key = format!("{}\0{}", wing_name, room_name);
            let room_node = if let Some(cached) = room_node_cache.get(&cache_key) {
                cached.clone()
            } else {
                let wing_node = node_store.create_node(&wing_name, root.id, now)?;
                let fresh = node_store.create_node(&room_name, wing_node.id, now)?;
                room_node_cache.insert(cache_key, fresh.clone());
                fresh
            };

            let lineage_id = frame.lineage_id.unwrap_or_else(Uuid::new_v4);
            let drawer_id = crate::drawer_id_mint::mint_drawer_id();
            // Per-record capture timestamp (schema v1.2): when set on the
            // frame, use it as filed_at and HLC physical-time seed for this
            // drawer. When absent, the batch `now` is used, so every drawer
            // without a capture date uses the batch clock.
            let drawer_filed_at = frame.capture_date.unwrap_or(now);
            // Chest placement (ADR-026, spec § 12), per drawer: a room's
            // chests can differ between two frames of one batch only if the
            // batch itself re-binned, which it never does, so the per-frame
            // read is one node query per room.
            let parent_node_id = node_store.placement_parent(
                room_node.id, &frame.content, is_hidden_adjective(frame.sensitivity))?;
            let mut drawer = Drawer::new(
                drawer_id,
                frame.content,
                parent_node_id.to_string(),
                frame.added_by,
                drawer_filed_at,
                frame.embedding_model_id,
            );
            drawer.adjective_bitmap = adj_bitmap;
            // Superseding drawers start with bit 27 clear; the span-encode
            // duty picks them up through span_index_debt_batch.
            drawer.operational_bitmap = op_bitmap;
            drawer.provenance = provenance_bitmap;
            drawer.lineage_id = lineage_id;
            drawer.udc_code = frame.lattice_anchor.udc_code;
            drawer.udc_facets = frame.lattice_anchor.udc_facets;
            drawer.wikidata_qid = frame.lattice_anchor.wikidata_qid;
            drawer.wikidata_qids_secondary = frame.lattice_anchor.wikidata_qids_secondary;
            // Subject trio at birth — identical translation to capture().
            // subject_at uses drawer_filed_at for consistency with filed_at.
            if let Some(subject) = frame.subject {
                drawer.subject = Some(subject);
                drawer.subject_pipeline_version = Some(SUBJECT_PIPELINE_AI_V1.to_string());
                drawer.subject_at = Some(drawer_filed_at);
            }
            drawer.event_time = frame.event_time.unwrap_or(drawer_filed_at);

            let mut request = CaptureRequest::new(drawer);
            request.prior_id = frame.prior_id;
            request.lineage_id = frame.lineage_id;
            requests.push(request);
        }

        // ONE source transaction for the whole batch, in input order, so the
        // derived wing-lexicon fold runs once per wing. Unlike capture,
        // rollup_merkle_roots is deliberately omitted (O(N²) on a bulk
        // import); the deferred full-tree pass (rollup_all_merkle_roots) runs
        // after the batch. The store write maintains the container FP
        // aggregate after its commit (spec § 11.5 Option B).
        self.store.insert_capture_batch_with_metadata(&requests, now)
    }
}
