// Production adapter that implements `DreamingProposalSink` by routing all
// writes through the GLK `EstateCoordinator` verb surface (B-1 compliant).
// The write seam follows NEURONKIT_SPEC § 4 I-1 and § 5 B-1:
//
//   `propose` — delegates to `EstateCoordinator::propose`, which maps
//   the Brain-layer `ProposalKind` to the substrate's LocusKit kind and
//   dispatches to `Estate::propose`. The coordinator stamps the canonical
//   dreaming-daemon provenance (DreamingDaemon / Null confidence). After a
//   successful write, the sink emits a Think event with the stored proposal
//   id and `self.now as f64 / 1000.0` epoch seconds. THETA is the daemon's
//   proposing cycle; REM-ALPHA files no proposals, so it emits no Think.
//
//   `write_dreamed_tunnels` — delegates to
//   `EstateCoordinator::write_dreamed_tunnels` (GLK's R-284 dream sink) for
//   the pairs that cleared REM-ALPHA's § 12.5 gate: it creates a dreamed
//   tunnel, revives the pair's retired dreamed tunnel, or writes nothing when
//   the pair already has an active or declared tunnel.
//
//   `record_cycle_diary` — delegates to `EstateCoordinator::add_diary_entry`,
//   which resolves the handle and writes to the estate's DrawerStore.
//
//   `prune_recall_traces` — delegates to
//   `EstateCoordinator::prune_recall_traces` (reward-sweep cleanup).
//
//   `retire_tunnel` — delegates to `EstateCoordinator::retire_tunnel`
//   for unreinforced dreamed tunnels (REM-OMEGA, § 12.8).
//
//   `dream_cycle_will_start` / `dream_cycle_did_end` — delegate to
//   `EstateCoordinator::append_dream_cycle_marker` for cycle audit markers.
//
// ── Write error handling ─────────────────────────────────────────────
// The `DreamingProposalSink` trait methods are infallible (no `Result`
// return). Write failures are
// captured in the `write_errors` field so callers can inspect them after
// a cycle. Write failures do not abort the cycle; cycle-marker failures also
// log to stderr. Tests assert `write_errors.is_empty()`.
//
// ── Architecture note ────────────────────────────────────────────────
// Same layering rationale as `EstateDreamingReader`: lives in NeuronKit
// because it implements a NeuronKit trait. All writes route through the
// GLK coordinator.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod dreaming_kind_to_glk;
mod estate_dreaming_sink_impl;
mod dreaming_proposal_sink_for_estate_dreaming_sink;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

#[cfg(test)]
use crate::dreaming_cycle::{DreamingDiaryEntry, DreamingProposalSink, ProposeFrameOut};

/// Production adapter that binds `DreamingProposalSink` to a live estate
/// through the GLK `EstateCoordinator` verb surface.
///
/// Holds a coordinator reference and estate handle, routing all writes through GLK (B-1 compliance):
/// THETA proposals through `propose`, REM-ALPHA's dreamed tunnels through
/// `write_dreamed_tunnels`, diaries, trace prunes, OMEGA retirements and cycle markers.
/// Accumulates any write errors in `write_errors` — the trait methods are
/// infallible, but callers should inspect this field after a cycle to detect
/// failures.
pub struct EstateDreamingSink<'a> {
    coordinator: &'a EstateCoordinator,
    handle: EstateHandle,
    /// Deterministic epoch-millisecond timestamp for proposal and diary rows.
    /// Successful `propose` calls emit Think events at `now as f64 / 1000.0`
    /// epoch seconds; callers supply this instant instead of reading a clock.
    now: i64,
    /// Accumulated write errors from GLK coordinator calls. Empty on success.
    pub write_errors: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Arc;

    use genius_locus_kit::coordinator::EstateCoordinator;
    use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;

    /// The sink instant for these tests, in epoch milliseconds, sub-second part included:
    /// 2026-03-14T15:09:26.535Z (R-221). The sink stores it as given.
    const SINK_NOW_MS: i64 = 1_773_500_966_535;

    fn make_coordinator_and_handle() -> (EstateCoordinator, EstateHandle) {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(store, OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        (coord, handle)
    }

    /// Capture a drawer with the given content and return its assigned row ID.
    fn capture_drawer(coord: &EstateCoordinator, handle: &EstateHandle, content: &str, now: i64) -> String {
        use locus_kit::estate_types::LatticeAnchor;
        use locus_kit::drawer_operational::CaptureChannel;
        use locus_kit::frames::CaptureFrame;
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "test-room",
            LatticeAnchor::udc("000"),
            "test",
            "no-embedding",
        );
        coord.capture(handle, frame, now).expect("capture").id
    }

    fn dream_pair(a: &str, b: &str) -> crate::dreaming_cycle::DreamTunnelPair {
        crate::dreaming_cycle::DreamTunnelPair { source_drawer_id: a.into(), target_drawer_id: b.into() }
    }

    #[test]
    fn dream_sink_creates_dreamed_tunnel_for_passing_pair() {
        let (coord, handle) = make_coordinator_and_handle();
        let a = capture_drawer(&coord, &handle, "alpha", SINK_NOW_MS);
        let b = capture_drawer(&coord, &handle, "beta", SINK_NOW_MS);
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        sink.write_dreamed_tunnels(&[dream_pair(&a, &b)], "dreaming-daemon", 1_773_500_966.535);
        assert!(sink.write_errors.is_empty());
        let tunnels = coord.all_tunnels(&handle).unwrap();
        assert_eq!(tunnels.len(), 1);
        assert_eq!(tunnels[0].source_drawer_id.as_deref(), Some(a.as_str()));
        assert_eq!(tunnels[0].target_drawer_id.as_deref(), Some(b.as_str()));
        assert!(tunnels[0].is_dreamed());
        assert!(!tunnels[0].is_retired());
        assert!(coord.recall_proposals(&handle).unwrap().is_empty());
    }

    #[test]
    fn dream_sink_revives_retired_dreamed_pair() {
        let (coord, handle) = make_coordinator_and_handle();
        let a = capture_drawer(&coord, &handle, "alpha", SINK_NOW_MS);
        let b = capture_drawer(&coord, &handle, "beta", SINK_NOW_MS);
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        sink.write_dreamed_tunnels(&[dream_pair(&a, &b)], "dreaming-daemon", 1_773_500_966.535);
        let id = coord.all_tunnels(&handle).unwrap()[0].id.clone();
        sink.retire_tunnel(&id, "dreaming-daemon", 1_773_500_967);
        assert!(coord.all_tunnels(&handle).unwrap()[0].is_retired());
        sink.write_dreamed_tunnels(&[dream_pair(&a, &b)], "dreaming-daemon", 1_773_501_026.535);
        assert!(sink.write_errors.is_empty());
        let tunnels = coord.all_tunnels(&handle).unwrap();
        assert_eq!(tunnels.len(), 1);
        assert_eq!(tunnels[0].id, id);
        assert!(tunnels[0].is_dreamed());
        assert!(!tunnels[0].is_retired());
    }

    #[test]
    fn dream_sink_error_surfaces_as_documented() {
        let store: Arc<dyn LocusDrawerStore> = Arc::new(InMemoryDrawerStore::new(0, None).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100).unwrap();
        let a = capture_drawer(&coord, &handle, "alpha", SINK_NOW_MS);
        let b = capture_drawer(&coord, &handle, "beta", SINK_NOW_MS);
        assert!(coord.all_tunnels(&handle).unwrap().is_empty());
        coord.close(&handle).unwrap();
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        sink.write_dreamed_tunnels(&[dream_pair(&a, &b)], "dreaming-daemon", 1_773_500_966.535);
        assert_eq!(sink.write_errors.len(), 1);
        assert!(sink.write_errors[0].starts_with("write_dreamed_tunnels:"));
        assert!(sink.write_errors[0].contains("EstateNotOpen"));
        drop(sink);
        let reopened = coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
        assert!(coord.all_tunnels(&reopened).unwrap().is_empty());
        assert!(coord.recall_proposals(&reopened).unwrap().is_empty());
    }

    #[test]
    fn dream_sink_declared_pair_blocks_creation() {
        use locus_kit::frames::TunnelCaptureFrame;
        let (coord, handle) = make_coordinator_and_handle();
        let a = capture_drawer(&coord, &handle, "alpha", SINK_NOW_MS);
        let b = capture_drawer(&coord, &handle, "beta", SINK_NOW_MS);
        let mut frame = TunnelCaptureFrame::new("w", "test-room", "w", "test-room", "declared", "user");
        frame.source_drawer_id = Some(b.clone());
        frame.target_drawer_id = Some(a.clone());
        coord.capture_tunnel(&handle, frame, SINK_NOW_MS).unwrap();
        let before = coord.all_tunnels(&handle).unwrap();
        assert_eq!(before.len(), 1);
        assert!(!before[0].is_dreamed());
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        sink.write_dreamed_tunnels(&[dream_pair(&a, &b)], "dreaming-daemon", 1_773_500_966.535);
        assert!(sink.write_errors.is_empty());
        assert_eq!(coord.all_tunnels(&handle).unwrap(), before);
    }

    #[test]
    fn non_tunnel_proposal_still_goes_to_propose() {
        let (coord, handle) = make_coordinator_and_handle();
        let a = capture_drawer(&coord, &handle, "alpha", SINK_NOW_MS);
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        sink.propose(ProposeFrameOut { target: a.clone(), kind: "miningPattern".into(), justification: "adjust".into() });
        assert!(sink.write_errors.is_empty());
        let proposals = coord.recall_proposals(&handle).unwrap();
        assert_eq!(proposals.len(), 1);
        assert_eq!(proposals[0].target_row_id, a);
        assert!(coord.all_tunnels(&handle).unwrap().is_empty());
    }

    #[test]
    fn propose_writes_proposal_through_glk() {
        let (coord, handle) = make_coordinator_and_handle();
        // GLK propose requires the target drawer to exist.
        let row_id = capture_drawer(&coord, &handle, "test content abc", SINK_NOW_MS - 1);
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        let frame = ProposeFrameOut {
            target: row_id.clone(),
            kind: "miningPattern".into(),
            justification: "dreaming: latent alignment".into(),
        };
        sink.propose(frame);
        assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
        // Verify the proposal landed via the coordinator's read surface.
        let proposals = coord.recall_proposals(&handle).expect("proposals");
        assert_eq!(proposals.len(), 1, "expected one proposal");
        assert_eq!(proposals[0].target_row_id, row_id);
        assert_eq!(
            proposals[0].justification.as_deref(),
            Some("dreaming: latent alignment")
        );
        assert_eq!(proposals[0].filed_at, SINK_NOW_MS, "proposal filed_at must be the sink's epoch-ms instant");
    }

    #[test]
    fn record_cycle_diary_writes_entry_through_glk() {
        let (coord, handle) = make_coordinator_and_handle();
        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        let entry = DreamingDiaryEntry {
            agent_name: "dreaming-daemon".into(),
            entry: "dreaming cycle 1: considered 3, proposed 2, suppressed 0, below-threshold 1"
                .into(),
            topic: "dreaming-cycle".into(),
            wing: "wing_dreaming-daemon".into(),
            room: "diary".into(),
        };
        sink.record_cycle_diary(entry);
        assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
        // Verify the diary entry landed via the coordinator's read surface.
        let entries = coord
            .diary_entries(&handle, "dreaming-daemon", 10)
            .expect("diary_entries");
        assert_eq!(entries.len(), 1, "expected one diary entry");
        assert_eq!(entries[0].agent_name, "dreaming-daemon");
        assert_eq!(entries[0].topic, "dreaming-cycle");
        assert_eq!(entries[0].filed_at, SINK_NOW_MS);
    }

    #[test]
    fn round_trip_daemon_cycle_writes_dreamed_tunnel_and_diary() {
        use crate::dreaming_cycle::{
            DreamingDaemon, DreamingPolicy, DreamingSubstrateReader,
            RecallTraceItem, RecallTraceRewardSource, TunnelLink,
        };

        let (coord, handle) = make_coordinator_and_handle();
        // Capture drawers so the dreaming cycle's proposals can target
        // real estate rows. The stub reader returns these ids as recall
        // trace targets and co-occurrence endpoints.
        let id_a = capture_drawer(&coord, &handle, "content a", SINK_NOW_MS - 1_000);
        let id_b = capture_drawer(&coord, &handle, "content b", SINK_NOW_MS - 999);

        struct IdReader { a: String, b: String }
        impl DreamingSubstrateReader for IdReader {
            fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
                vec![
                    RecallTraceItem { target: self.a.clone(), used: true },
                    RecallTraceItem { target: self.b.clone(), used: true },
                ]
            }
            /// Returns 9 windows for pair (a, b) so coRecallCount(a,b)=9 after
            /// drain. This test calls run_cycle once, so this method is called once.
            /// min_attempts=1 gate clears easily; traces a+b used → proposal emits.
            fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
                (0..9)
                    .map(|_| vec![self.a.clone(), self.b.clone()])
                    .collect()
            }
            fn existing_tunnels(&self) -> Vec<TunnelLink> {
                vec![]
            }
        }

        let mut sink = EstateDreamingSink::new(&coord, handle.clone(), SINK_NOW_MS);
        let reader = IdReader { a: id_a, b: id_b };
        let reward = RecallTraceRewardSource;
        let policy = DreamingPolicy {
            min_success_rate: 0.0,
            min_confidence: 0.7,
            min_attempts: 1,
            tick_interval_ms: 30_000,
            event_observation_threshold: 1,
            ..DreamingPolicy::default()
        };
        let mut daemon = DreamingDaemon::new(policy);

        // run_cycle takes epoch seconds; SINK_NOW_MS is the same instant in milliseconds.
        let report = daemon.run_cycle(SINK_NOW_MS as f64 / 1_000.0, "test-cycle", &reader, &reward, &mut sink);

        assert!(sink.write_errors.is_empty(), "write errors: {:?}", sink.write_errors);
        assert!(report.proposals_emitted.is_empty());
        assert_eq!(report.dreamed_tunnel_pairs.len(), 1);
        let tunnels = coord.all_tunnels(&handle).unwrap();
        assert_eq!(tunnels.len(), 1);
        assert!(tunnels[0].is_dreamed());
        // One diary entry per cycle, readable through GLK.
        let diary = coord.diary_entries(&handle, "dreaming-daemon", 10).expect("diary");
        assert_eq!(diary.len(), 1);
        assert!(diary[0].entry.contains("proposed 0"));
        assert!(coord.recall_proposals(&handle).unwrap().is_empty());
    }
}
