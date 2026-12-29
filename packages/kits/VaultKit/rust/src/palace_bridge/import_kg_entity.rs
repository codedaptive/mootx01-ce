use genius_locus_kit::handle::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID as EMBEDDING_MODEL_ID;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::added_by::ADDED_BY;
use super::estate_snapshot::EstateSnapshot;
use super::fallback_udc::FALLBACK_UDC;
use super::import_exportability::import_exportability;
use super::kg_entity_row::KgEntityRow;
use super::PalaceBridge;
use crate::drawer_mapping::{discipline_violation_reason, iso8601_to_ms, DrawerMapping};
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use crate::mem_palace_chroma_adapter::canonical_iso8601_from_mem_palace;
use crate::vault_bridge::ImportReport;

impl PalaceBridge {

    pub(super) fn import_kg_entity(
        &self,
        coordinator: &EstateCoordinator,
        row: KgEntityRow<'_>,
        handle: &EstateHandle,
        snapshot: &EstateSnapshot<'_>,
        now: i64,
        report: &mut ImportReport,
    ) -> Result<Option<String>, VaultKitError> {
        let KgEntityRow { id, name, created_at } = row;
        let EstateSnapshot {
            existing_lineage_ids,
            existing_sensitivity,
            tombstoned_lineage_ids,
            existing_content_by_lineage,
            existing_drawer_id_by_lineage,
            ..
        } = snapshot;
        let content = if name.is_empty() { id } else { name };
        let lineage_id = DrawerMapping::lineage_id(id);

        if tombstoned_lineage_ids.contains(&lineage_id) {
            report.drawers_skipped_tombstoned += 1;
            return Ok(None);
        }
        if existing_content_by_lineage.get(&lineage_id).map(|s| s.as_str()) == Some(content) {
            report.drawers_skipped_unchanged += 1;
            return Ok(existing_drawer_id_by_lineage.get(&lineage_id).cloned());
        }

        let event_time_ms: Option<i64> = created_at
            .and_then(canonical_iso8601_from_mem_palace)
            .and_then(|s| iso8601_to_ms(&s));

        let sensitivity = existing_sensitivity
            .get(&lineage_id)
            .copied()
            .unwrap_or(AdjectiveSensitivity::Normal);

        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::ImportedFile,
            "knowledge_graph/entities",
            LatticeAnchor::udc(FALLBACK_UDC),
            ADDED_BY,
            EMBEDDING_MODEL_ID,
        );
        frame.sensitivity = sensitivity;
        frame.exportability = import_exportability(None, sensitivity);
        frame.kind = ContentKind::Prose;
        frame.lineage_id = Some(lineage_id);
        // event_time_ms is epoch-MILLISECONDS (iso8601_to_ms) and
        // CaptureFrame.event_time is now epoch-MILLISECONDS too, as is
        // `now` (wall_now), so it flows straight through with no unit conversion
        // — the source's sub-second precision is preserved end to end.
        frame.event_time = Some(event_time_ms.unwrap_or(now));
        frame.wing = Some("knowledge_graph".to_owned());

        let is_update = existing_lineage_ids.contains(&lineage_id);
        let drawer = match coordinator.capture(handle, frame, now) {
            Ok(drawer) => drawer,
            Err(e) if discipline_violation_reason(&e).is_some() => {
                if is_update {
                    report.drawers_skipped_partial_write += 1;
                } else {
                    report.items_skipped += 1;
                }
                return Ok(None);
            }
            Err(e) => return Err(verb_dispatch_failure(e)),
        };

        if is_update {
            report.drawers_updated += 1;
        } else {
            report.drawers_written += 1;
        }
        report.fdc_unclassified += 1;
        Ok(Some(drawer.id))
    }
}
