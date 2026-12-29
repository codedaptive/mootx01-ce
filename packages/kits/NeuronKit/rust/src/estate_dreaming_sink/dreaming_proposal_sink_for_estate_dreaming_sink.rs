// estate_dreaming_sink/dreaming_proposal_sink_for_estate_dreaming_sink.rs
//
// `DreamingProposalSink` for `EstateDreamingSink`.
// Over 150 lines: one impl block, S-535.

use genius_locus_kit::verbs::frames::ProposeFrame as GlkProposeFrame;
use genius_locus_kit::{DreamGateVerdict, DreamedTunnelCandidate};
use intellectus_lib::{report, EventKind, StatSample};
use substrate_types::noun_type::NounType;
use uuid::Uuid;
use crate::dreaming_cycle::{
    DreamTunnelPair, DreamingDiaryEntry, DreamingProposalSink, ProposeFrameOut,
};

use super::EstateDreamingSink;
use super::dreaming_kind_to_glk::dreaming_kind_to_glk;

impl<'a> DreamingProposalSink for EstateDreamingSink<'a> {
    /// Store a proposal through `EstateCoordinator::propose`, which maps the
    /// Brain-layer kind and stamps canonical dreaming-daemon provenance.
    /// On success, emit one Think event with the stored proposal id and
    /// `self.now as f64 / 1000.0` epoch seconds. The daemon calls it from THETA;
    /// REM-ALPHA writes dreamed tunnels instead. Write failures are appended to
    /// `self.write_errors` without emitting an event.
    fn propose(&mut self, frame: ProposeFrameOut) {
        let glk_frame = GlkProposeFrame {
            target: frame.target,
            kind: dreaming_kind_to_glk(&frame.kind),
            justification: Some(frame.justification),
        };
        match self.coordinator.propose(&self.handle, glk_frame, self.now) {
            Ok(p) => {
                // The estate string is the uppercase hyphenated UUID that Swift's
                // uuidString renders, so both ports emit the same Think estate.
                report!(StatSample::event(
                    EventKind::Think,
                    NounType::Proposal as i64,
                    p.id,
                    Uuid::from_bytes(self.handle.estate_uuid).to_string().to_uppercase(),
                    self.now as f64 / 1000.0,
                ));
            }
            Err(e) => {
                self.write_errors.push(format!("propose: {e:?}"));
            }
        }
    }

    /// Write REM-ALPHA's cleared pairs through `EstateCoordinator::write_dreamed_tunnels`
    /// in one call, with `limit` equal to the number of pairs. Each pair becomes a
    /// `DreamedTunnelCandidate` with gate `Passed` and a fresh v4 UUID for the row a
    /// create writes; the id is minted here, at the I/O edge, so the daemon stays
    /// deterministic. `now_epoch_secs` converts to epoch milliseconds here. The
    /// per-pair outcomes are not returned to the daemon. A failure is appended to
    /// `self.write_errors`; an empty list makes no call.
    fn write_dreamed_tunnels(&mut self, pairs: &[DreamTunnelPair], changed_by: &str, now_epoch_secs: f64) {
        if pairs.is_empty() {
            return;
        }
        let candidates: Vec<DreamedTunnelCandidate> = pairs
            .iter()
            .map(|pair| DreamedTunnelCandidate {
                source_drawer_id: pair.source_drawer_id.clone(),
                target_drawer_id: pair.target_drawer_id.clone(),
                gate: DreamGateVerdict::Passed,
                new_tunnel_id: Uuid::new_v4(),
            })
            .collect();
        if let Err(e) = self.coordinator.write_dreamed_tunnels(
            &self.handle,
            &candidates,
            candidates.len(),
            changed_by,
            substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs),
        ) {
            self.write_errors.push(format!("write_dreamed_tunnels: {e:?}"));
        }
    }

    /// Record a cycle diary entry. Delegates to
    /// `EstateCoordinator::add_diary_entry`. Write failures are appended
    /// to `self.write_errors`.
    fn record_cycle_diary(&mut self, entry: DreamingDiaryEntry) {
        if let Err(e) = self.coordinator.add_diary_entry(
            &self.handle,
            &entry.agent_name,
            &entry.entry,
            &entry.topic,
            "no-embedding",
            self.now,
        ) {
            self.write_errors.push(format!("record_cycle_diary: {e:?}"));
        }
    }

    /// Delete recall-trace rows older than `cutoff_iso` (the post-reward-sweep
    /// prune). Delegates to `EstateCoordinator::prune_recall_traces`. Write
    /// failures are appended to `self.write_errors` — the trait method is
    /// infallible, so a storage fault must not abort the cycle.
    fn prune_recall_traces(&mut self, cutoff_iso: &str) {
        if let Err(e) = self.coordinator.prune_recall_traces(&self.handle, cutoff_iso) {
            self.write_errors.push(format!("prune_recall_traces: {e:?}"));
        }
    }

    /// Retire a tunnel by flipping bit 13 of its `operational_bitmap`.
    ///
    /// Called by `run_omega_cycle` for each unreinforced dreamed tunnel. Delegates to
    /// `EstateCoordinator::retire_tunnel`, which delegates to `Estate::retire_tunnel`
    /// (B-1: NeuronKit never touches the substrate directly). Infallible — write
    /// failures are appended to `self.write_errors` so a single retire failure does
    /// not abort the OMEGA sweep.
    ///
    /// `changed_by` is the agent tag ("dreaming-daemon") for audit logs.
    /// `now_epoch_secs` is the deterministic cycle timestamp (i64 for SQLite TEXT rows).
    fn retire_tunnel(&mut self, tunnel_id: &str, changed_by: &str, now_epoch_secs: i64) {
        if let Err(e) = self.coordinator.retire_tunnel(
            &self.handle,
            tunnel_id,
            changed_by,
            now_epoch_secs,
        ) {
            self.write_errors.push(format!("retire_tunnel({tunnel_id}): {e:?}"));
        }
    }

    /// Dream-cycle bracket, start side: `dreamStart` marker through the
    /// GLK seam. The governor or daemon caller owns `session_id`; this sink
    /// persists it unchanged as the dream-cycle audit marker. Errors accumulate in `write_errors` (a marker failure must
    /// never fail the cycle). `now_epoch_secs` converts to the HLC
    /// boundary's epoch-milliseconds here, at the I/O edge.
    fn dream_cycle_will_start(&mut self, session_id: &str, now_epoch_secs: f64) {
        if let Err(e) = self.coordinator.append_dream_cycle_marker(
            &self.handle,
            "dreamStart",
            session_id,
            substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs),
        ) {
            // Best-effort, but LOGGED to stderr as well as write_errors — the
            // accumulator is not read on the production path, and a silently
            // failing marker facility defeats the audit purpose.
            eprintln!("[neuronkit] dream_cycle_will_start marker failed: {e:?}");
            self.write_errors.push(format!("dream_cycle_will_start: {e:?}"));
        }
    }

    /// Dream-cycle end bracket — persists the same caller-owned session id as the start.
    fn dream_cycle_did_end(&mut self, session_id: &str, now_epoch_secs: f64) {
        if let Err(e) = self.coordinator.append_dream_cycle_marker(
            &self.handle,
            "dreamEnd",
            session_id,
            substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs),
        ) {
            // Best-effort, but LOGGED to stderr as well as write_errors — the
            // accumulator is not read on the production path, and a silently
            // failing marker facility defeats the audit purpose.
            eprintln!("[neuronkit] dream_cycle_did_end marker failed: {e:?}");
            self.write_errors.push(format!("dream_cycle_did_end: {e:?}"));
        }
    }
}
