// estate_maintenance_sink/maintenance_proposal_sink_for_estate_maintenance_sink.rs
//
// `MaintenanceProposalSink` for `EstateMaintenanceSink`.

use genius_locus_kit::verbs::frames::ProposeFrame as GlkProposeFrame;
use genius_locus_kit::verbs::SystemStateProposeFrame;
use locus_kit::diary_entry::DiaryEntry as LkDiaryEntry;
use crate::maintenance_cycle::{MaintenanceDiaryEntry, MaintenanceProposalSink, ProposeFrameOut};

use super::EstateMaintenanceSink;
use super::is_system_state_kind::is_system_state_kind;
use super::maintenance_kind_to_glk::maintenance_kind_to_glk;

impl<'a> MaintenanceProposalSink for EstateMaintenanceSink<'a> {
    /// Emit a remediation proposal (step 5).
    ///
    /// An audit-integrity or by-reference-drift proposal targets the estate's
    /// own state and goes through GLK `propose_system_state` under the id
    /// `maintenance-<now>-<target>`. A drawer-target proposal (decay,
    /// tombstone, enrichment) goes through GLK `propose`, which stamps its own
    /// id and provenance. A refusal or failure is appended to
    /// `self.write_errors` and returned as `Err`.
    fn propose(&mut self, frame: ProposeFrameOut) -> Result<(), String> {
        let kind = maintenance_kind_to_glk(&frame.kind);
        let written = if is_system_state_kind(&frame.kind) {
            let system_frame = SystemStateProposeFrame {
                id: self.system_state_id(&frame.target),
                target: frame.target,
                kind,
                justification: Some(frame.justification),
            };
            self.coord.propose_system_state(&self.handle, system_frame, self.now).map(drop)
        } else {
            let glk_frame = GlkProposeFrame {
                target: frame.target,
                kind,
                justification: Some(frame.justification),
            };
            self.coord.propose(&self.handle, glk_frame, self.now).map(drop)
        };
        written.map_err(|e| {
            let reason = format!("propose: {e:?}");
            self.write_errors.push(reason.clone());
            reason
        })
    }

    /// Record exactly one diary entry per cycle (step 6) through GLK
    /// `add_whole_diary_entry`, under a deterministic id. Write failures are
    /// appended to `self.write_errors`.
    fn record_cycle_diary(&mut self, entry: MaintenanceDiaryEntry) {
        let diary = LkDiaryEntry {
            id: self.next_id(),
            agent_name: entry.agent_name,
            entry: entry.entry,
            topic: entry.topic,
            wing: entry.wing,
            room: entry.room,
            filed_at: self.now,
            // Maintenance-cycle diary entries carry no embedding, so the model
            // ID is the genuine "no-embedding" marker, not a version string.
            embedding_model_id: "no-embedding".into(),
            tombstoned_at: None,
            removed_by_batch: None,
            operational_bitmap: 0,
            // Maintenance-cycle entries are system-generated; no explicit
            // quality signal is available at write time. Reward derives from
            // the recall trace during the next dreaming tick.
            reward: None,
            reward_provenance: None,
        };
        if let Err(e) = self.coord.add_whole_diary_entry(&self.handle, &diary) {
            self.write_errors.push(format!("record_cycle_diary: {e:?}"));
        }
    }

    /// Update a drawer's provenance bitmap after a QID-pending retry, through
    /// GLK `update_enrichment_status`. Converts the method's `now_epoch_secs`
    /// to epoch milliseconds for the audit.
    ///
    /// Write failures are appended to `self.write_errors`; the daemon never
    /// panics on a sink write failure; the pending row will be
    /// retried on the next maintenance cycle.
    fn update_enrichment_status(
        &mut self,
        row_id: &str,
        new_provenance: i64,
        now_epoch_secs: f64,
    ) {
        let now_millis = substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs);
        if let Err(e) = self.coord.update_enrichment_status(
            &self.handle,
            row_id,
            new_provenance,
            // The maintenance daemon is the stable audit actor for QID retry
            // writes — the same name the cycle diary entries are filed under.
            "maintenance-daemon",
            now_millis,
        ) {
            self.write_errors.push(format!("update_enrichment_status({row_id}): {e:?}"));
        }
    }
}
