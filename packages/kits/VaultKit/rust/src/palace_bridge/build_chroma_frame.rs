use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID as EMBEDDING_MODEL_ID;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::added_by::ADDED_BY;
use super::chroma_frame_inputs::ChromaFrameInputs;
use super::estate_snapshot::EstateSnapshot;
use super::fallback_udc::FALLBACK_UDC;
use super::import_exportability::import_exportability;
use super::resolve_room::resolve_room;
use super::sensitivity_from_label::sensitivity_from_label;
use super::PalaceBridge;
use crate::drawer_mapping::{iso8601_to_ms, DrawerMapping};
use crate::mem_palace_chroma_adapter::canonical_iso8601_from_mem_palace;

impl PalaceBridge {
    pub(super) fn build_chroma_frame(
        &self,
        inputs: ChromaFrameInputs<'_>,
        snapshot: &EstateSnapshot<'_>,
    ) -> Option<(CaptureFrame, bool)> {
        let ChromaFrameInputs { embedding_id, metadata, now, report, present_ids } = inputs;
        let EstateSnapshot {
            existing_lineage_ids,
            existing_sensitivity,
            tombstoned_lineage_ids,
            existing_content_by_lineage,
            existing_exportability,
            existing_drawer_id_by_lineage,
        } = snapshot;
        let content = metadata.get("chroma:document").map(|s| s.as_str()).unwrap_or("");
        if content.is_empty() {
            report.items_skipped += 1;
            return None;
        }
        let lineage_id = DrawerMapping::lineage_id(embedding_id);
        if tombstoned_lineage_ids.contains(&lineage_id) {
            report.drawers_skipped_tombstoned += 1;
            return None;
        }
        // Sensitivity floor parsed BEFORE the content-idempotent skip so a
        // re-import of unchanged content that carries a higher sensitivity tier
        // still applies the upgrade.
        let requested = sensitivity_from_label(metadata.get("sensitivity").map(|s| s.as_str()));
        let floored = if let Some(existing) = existing_sensitivity.get(&lineage_id) {
            if existing.raw_value() > requested.raw_value() { *existing } else { requested }
        } else {
            requested
        };
        // Derive exportability BEFORE the content-idempotent skip so a
        // public→private label change on unchanged content is not suppressed
        // (an exportability-only change must reach the guard, or the stale public
        // bit would remain in the estate).
        let would_be_exportability =
            import_exportability(metadata.get("exportability").map(String::as_str), floored);
        let existing_tier_raw = existing_sensitivity.get(&lineage_id).map(|s| s.raw_value());
        let is_sensitivity_upgrade = existing_tier_raw.map(|r| floored.raw_value() > r).unwrap_or(false);
        let is_exportability_change = existing_exportability
            .get(&lineage_id)
            .map(|e| *e != would_be_exportability)
            .unwrap_or(false);
        if existing_content_by_lineage.get(&lineage_id).map(|s| s.as_str()) == Some(content)
            && !is_sensitivity_upgrade
            && !is_exportability_change
        {
            report.drawers_skipped_unchanged += 1;
            if let Some(id) = existing_drawer_id_by_lineage.get(&lineage_id) {
                present_ids.insert(id.clone());
            }
            return None;
        }
        let wing: Option<String> = metadata.get("wing").filter(|s| !s.is_empty()).cloned();
        let room = resolve_room(metadata, wing.as_deref());
        let event_time_ms: Option<i64> = metadata
            .get("filed_at")
            .and_then(|s| canonical_iso8601_from_mem_palace(s))
            .and_then(|s| iso8601_to_ms(&s));
        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::ImportedFile,
            &room,
            LatticeAnchor::udc(FALLBACK_UDC),
            ADDED_BY,
            EMBEDDING_MODEL_ID,
        );
        frame.sensitivity = floored;
        // Re-use the exportability derived above (before the skip check).
        frame.exportability = would_be_exportability;
        frame.kind = ContentKind::Prose;
        frame.lineage_id = Some(lineage_id);
        // event_time_ms is epoch-MILLISECONDS (iso8601_to_ms) and
        // CaptureFrame.event_time is now epoch-MILLISECONDS too, as is
        // `now` (wall_now), so it flows straight through with no unit conversion
        // — the source's sub-second precision is preserved end to end.
        frame.event_time = Some(event_time_ms.unwrap_or(now));
        frame.wing = wing;
        let is_update = existing_lineage_ids.contains(&lineage_id);
        Some((frame, is_update))
    }
}
