use crate::drawer_mapping::DrawerMapping;
use locus_kit::{
    dataset_handle::IMPORT_EMBEDDING_MODEL_ID as EMBEDDING_MODEL_ID,
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
    provenance::{Channel, SourceType},
};
// EMBEDDING_MODEL_ID: aliased from locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID above.

use super::import_defaults::ADDED_BY;
use super::JsonSeedRecord;

/// UDC sentinel for unclassified content — exactly the anchor
/// `PalaceBridge::build_chroma_frame` stamps; the GLK capture seam
/// classifies on ingestion when the sentinel is present.
const FALLBACK_UDC: &str = "000";

// MARK: Phase 4 — pure frame build (file order)

/// Build one `CaptureFrame` per record of `records`, in the order given (FILE
/// ORDER for a whole seed), with explicit lineage (from the record id) and
/// explicit `event_time` (validated at parse). Pure: no estate access, no
/// clock — same input, same frames, every time, across ports.
///
/// `default_wing` fills records that omit `wing`; `None` leaves the frame
/// wing `None` so the estate default wing applies at capture.
pub fn build_frames(records: &[JsonSeedRecord], default_wing: Option<&str>) -> Vec<CaptureFrame> {
    records
        .iter()
        .map(|record| {
            let mut frame = CaptureFrame::new(
                record.content.as_str(),
                CaptureChannel::ImportedFile,
                record.room.as_str(),
                // Sentinel UDC anchor exactly as build_chroma_frame does.
                LatticeAnchor::udc(FALLBACK_UDC),
                ADDED_BY,
                EMBEDDING_MODEL_ID,
            );
            frame.sensitivity = record.sensitivity;
            frame.exportability = record.exportability;
            frame.kind = record.kind;
            // Provenance: imported from a file (same stamps as
            // DrawerMapping's vault import path).
            frame.provenance_channel = Channel::FileImport;
            frame.source_type = SourceType::Imported;
            frame.lineage_id = Some(DrawerMapping::lineage_id(&record.id));
            frame.event_time = Some(record.event_time_ms);
            frame.wing = record
                .wing
                .clone()
                .or_else(|| default_wing.map(str::to_string));
            // Schema v1.2: per-record capture timestamp. When Some,
            // capture_batch uses this as filed_at rather than the batch now.
            // None → batch now.
            frame.capture_date = record.capture_date_ms;
            frame
        })
        .collect()
}
