use std::collections::HashSet;

use genius_locus_kit::handle::EstateHandle;
use locus_kit::frames::TunnelCaptureFrame;
use locus_kit::tunnel_operational::TunnelKind;

use super::added_by::ADDED_BY;
use super::tunnel_record::TunnelRecord;
use super::PalaceBridge;
use crate::drawer_mapping::DrawerMapping;
use crate::error::{locus_kit_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use crate::vault_bridge::ImportReport;

impl PalaceBridge {

    pub(super) fn import_tunnel_record(
        &self,
        coordinator: &EstateCoordinator,
        record: &TunnelRecord,
        handle: &EstateHandle,
        existing_sigs: &mut HashSet<Vec<u8>>,
        now: i64,
        report: &mut ImportReport,
    ) -> Result<(), VaultKitError> {
        let raw_label = record.label.as_deref().unwrap_or("");
        // Resolved label: non-empty, even for unlabeled tunnels (I-5).
        let resolved_label = if raw_label.is_empty() {
            format!(
                "{}/{} -> {}/{}",
                record.source.wing, record.source.room,
                record.target.wing, record.target.room
            )
        } else {
            raw_label.to_owned()
        };

        // Guard 4: tunnel signature dedup. Signature uses resolved_label so it
        // matches what was stored in the prior import.
        let sig = DrawerMapping::tunnel_signature(
            &record.source.wing,
            &record.source.room,
            &record.target.room,
            &resolved_label,
            TunnelKind::References,
        )
        .into_bytes();
        if existing_sigs.contains(&sig) {
            return Ok(());
        }
        existing_sigs.insert(sig);

        let frame = TunnelCaptureFrame::new(
            &record.source.wing,
            &record.source.room,
            &record.target.wing,
            &record.target.room,
            &resolved_label,
            ADDED_BY,
        );

        coordinator
            .estate_for(handle)
            .map_err(|e| VaultKitError::VerbError(format!("{e}")))?
            .capture_tunnel(frame, now)
            .map_err(|e| locus_kit_failure("capture", e))?;
        report.tunnels_created += 1;
        Ok(())
    }
}
