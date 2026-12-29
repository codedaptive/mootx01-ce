//! Twins: Swift DreamingAlphaDeclaredEstateTests.swift. Real GLK scored recall
//! and dreaming queue, production reader/sink, and persisted Locus tunnel rows.
use std::collections::BTreeSet;
use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use neuron_kit::dreaming_cycle::{
    DreamingDaemon, DreamingDiaryEntry, DreamingPolicy, DreamingProposalSink,
    DreamTunnelPair, ProposeFrameOut, RecallTraceRewardSource,
};
use neuron_kit::{EstateDreamingReader, EstateDreamingSink};

const NOW_MS: i64 = 1_700_000_000_000;
const NOW_SECS: f64 = 1_700_000_000.0;

/// Observes calls but delegates every write, retirement and marker to the real
/// estate adapter. Its write_errors are checked after each cycle.
struct ObservedEstateSink<'a> {
    base: EstateDreamingSink<'a>,
    batches: Vec<Vec<DreamTunnelPair>>,
    retired_ids: Vec<String>,
    proposals: usize,
}

impl<'a> ObservedEstateSink<'a> {
    fn new(coord: &'a EstateCoordinator, handle: &EstateHandle, now_ms: i64) -> Self {
        Self {
            base: EstateDreamingSink::new(coord, handle.clone(), now_ms),
            batches: Vec::new(), retired_ids: Vec::new(), proposals: 0,
        }
    }
}

impl DreamingProposalSink for ObservedEstateSink<'_> {
    fn propose(&mut self, frame: ProposeFrameOut) {
        self.proposals += 1;
        self.base.propose(frame);
    }
    fn record_cycle_diary(&mut self, entry: DreamingDiaryEntry) {
        self.base.record_cycle_diary(entry);
    }
    fn prune_recall_traces(&mut self, cutoff_iso: &str) {
        self.base.prune_recall_traces(cutoff_iso);
    }
    fn retire_tunnel(&mut self, id: &str, changed_by: &str, now_epoch_secs: i64) {
        self.retired_ids.push(id.to_owned());
        self.base.retire_tunnel(id, changed_by, now_epoch_secs);
    }
    fn write_dreamed_tunnels(&mut self, pairs: &[DreamTunnelPair], changed_by: &str, now_epoch_secs: f64) {
        self.batches.push(pairs.to_vec());
        self.base.write_dreamed_tunnels(pairs, changed_by, now_epoch_secs);
    }
    fn dream_cycle_will_start(&mut self, session_id: &str, now_epoch_secs: f64) {
        self.base.dream_cycle_will_start(session_id, now_epoch_secs);
    }
    fn dream_cycle_did_end(&mut self, session_id: &str, now_epoch_secs: f64) {
        self.base.dream_cycle_did_end(session_id, now_epoch_secs);
    }
}

fn with_estate(drawers: usize, body: impl FnOnce(&EstateCoordinator, &EstateHandle, &[String])) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("alpha-declared-integration"), 0, 100).expect("open");
    let ids: Vec<String> = (0..drawers).map(|index| {
        let frame = CaptureFrame::new(
            format!("alpha estate drawer {index}"), CaptureChannel::Typed,
            "alpha-estate", LatticeAnchor::udc("547"), "integration", "test-model-v1",
        );
        coord.capture(&handle, frame, NOW_MS).expect("capture").id
    }).collect();
    body(&coord, &handle, &ids);
    coord.close(&handle).expect("close estate");
}

fn co_recall(coord: &EstateCoordinator, handle: &EstateHandle, ids: &[String], now_ms: i64) {
    let mut frame = RecallFrame::new(vec![Filter::CurrentlyBelieve]);
    frame.limit = Some(10);
    let request = GLKRecallRequest::new(
        frame, GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 10,
        RecallFallbackPolicy::FailClosed, RecallOrigin::External,
    );
    let result = coord.recall_scored(handle, request, now_ms).expect("external scored recall");
    let surfaced: BTreeSet<String> = result.hits.iter().map(|hit| hit.id.clone()).collect();
    assert_eq!(surfaced, ids.iter().cloned().collect());
}

fn reader<'a>(coord: &'a EstateCoordinator, handle: &EstateHandle, now: f64) -> EstateDreamingReader<'a> {
    // All actual recall traces here are unused: zero reward and zero baseline
    // give confidence 0.5 independently of the trace window's width. The real
    // queue is still drained; no supplied windows or fake reader are involved.
    EstateDreamingReader::new(coord, handle, "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z", now).expect("reader")
}

fn daemon(attempts: i64) -> DreamingDaemon {
    DreamingDaemon::new(DreamingPolicy {
        min_success_rate: 0.0, min_confidence: 0.5, min_attempts: attempts,
        ..DreamingPolicy::default()
    })
}

fn pair_key(a: &str, b: &str) -> String {
    let mut ids = [a, b];
    ids.sort();
    ids.join("|")
}

fn keys(pairs: &[DreamTunnelPair]) -> BTreeSet<String> {
    pairs.iter().map(|pair| pair_key(&pair.source_drawer_id, &pair.target_drawer_id)).collect()
}

fn expect_declared_suppression(retired: bool) {
    with_estate(4, |coord, handle, ids| {
        let mut frame = TunnelCaptureFrame::new("w", "alpha-estate", "w", "alpha-estate", "declared", "user");
        frame.source_drawer_id = Some(ids[1].clone());
        frame.target_drawer_id = Some(ids[0].clone());
        let declared = coord.capture_tunnel(handle, frame, NOW_MS).expect("declare reversed pair");
        if retired {
            coord.retire_tunnel(handle, &declared.id, "user", NOW_SECS as i64).expect("retire declared");
        }
        let before = coord.all_tunnels(handle).expect("declared rows").into_iter()
            .find(|row| row.id == declared.id).expect("stored declared row");
        assert!(!before.is_dreamed());
        assert_eq!(before.is_retired(), retired);
        co_recall(coord, handle, ids, NOW_MS);
        let input = reader(coord, handle, NOW_SECS);
        let mut sink = ObservedEstateSink::new(coord, handle, NOW_MS);
        let report = daemon(1).run_cycle(NOW_SECS, "declared-alpha", &input, &RecallTraceRewardSource, &mut sink);
        assert!(sink.base.write_errors.is_empty(), "{:?}", sink.base.write_errors);
        // Four recalled drawers form six pairs: the declared pair is absent,
        // and these five explicit positive controls all reach storage.
        let expected = BTreeSet::from([
            pair_key(&ids[0], &ids[2]), pair_key(&ids[0], &ids[3]),
            pair_key(&ids[1], &ids[2]), pair_key(&ids[1], &ids[3]), pair_key(&ids[2], &ids[3]),
        ]);
        assert_eq!(report.candidates_considered, 6);
        assert_eq!(report.suppressed_duplicates, 1);
        assert_eq!(report.below_threshold, 0);
        assert_eq!(report.dreamed_tunnel_pairs.len(), 5);
        assert_eq!(keys(&report.dreamed_tunnel_pairs), expected);
        assert!(report.proposals_emitted.is_empty());
        assert_eq!(sink.batches.len(), 1);
        assert_eq!(sink.batches[0].len(), 5);
        assert_eq!(keys(&sink.batches[0]), expected);
        assert_eq!(sink.proposals, 0);
        let rows = coord.all_tunnels(handle).expect("stored rows");
        assert_eq!(rows.len(), 6);
        assert_eq!(rows.iter().find(|row| row.id == declared.id), Some(&before));
        let dreamed: Vec<_> = rows.iter().filter(|row| row.is_dreamed()).collect();
        assert_eq!(dreamed.len(), 5);
        let stored: BTreeSet<String> = dreamed.iter().map(|row| pair_key(
            row.source_drawer_id.as_deref().expect("source"), row.target_drawer_id.as_deref().expect("target"),
        )).collect();
        assert_eq!(stored, expected);
    });
}

#[test]
fn declared_tunnel_blocks_alpha_through_estate() {
    expect_declared_suppression(false);
}

#[test]
fn retired_declared_tunnel_blocks_alpha_through_estate() {
    expect_declared_suppression(true);
}

#[test]
fn dreamed_tunnel_retired_by_omega_is_unretired_under_same_id_by_gated_co_recall() {
    with_estate(2, |coord, handle, ids| {
        let pair = DreamTunnelPair { source_drawer_id: ids[0].clone(), target_drawer_id: ids[1].clone() };
        let mut seed = EstateDreamingSink::new(coord, handle.clone(), NOW_MS);
        seed.write_dreamed_tunnels(&[pair], "dreaming-daemon", NOW_SECS);
        assert!(seed.write_errors.is_empty(), "{:?}", seed.write_errors);
        let original = coord.all_tunnels(handle).expect("initial row").remove(0);
        let active = coord.all_active_tunnels(handle).expect("active population");
        assert_eq!(active.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), [original.id.as_str()]);
        assert!(original.is_dreamed() && !original.is_retired());
        let mut engine = daemon(2);
        // Snapshots and sink timestamps are fresh for every cycle, while the
        // daemon retains the same accumulated co-recall attempts.
        let mut omega_sink = ObservedEstateSink::new(coord, handle, NOW_MS);
        let omega = engine.run_omega_cycle(NOW_SECS, &reader(coord, handle, NOW_SECS), &mut omega_sink).expect("OMEGA");
        assert!(omega_sink.base.write_errors.is_empty(), "{:?}", omega_sink.base.write_errors);
        assert_eq!(omega.candidates_considered, 1);
        assert_eq!(omega.suppressed_duplicates, 0);
        assert_eq!(omega_sink.retired_ids, [original.id.clone()]);
        let retired = coord.all_tunnels(handle).expect("retired rows");
        assert_eq!(retired.len(), 1);
        assert_eq!(retired[0].id, original.id);
        assert!(retired[0].is_retired());

        co_recall(coord, handle, ids, NOW_MS + 1_000);
        let mut first_sink = ObservedEstateSink::new(coord, handle, NOW_MS + 1_000);
        let first = engine.run_cycle(NOW_SECS + 1.0, "alpha-before-gate", &reader(coord, handle, NOW_SECS + 1.0), &RecallTraceRewardSource, &mut first_sink);
        assert!(first_sink.base.write_errors.is_empty(), "{:?}", first_sink.base.write_errors);
        assert_eq!(first.candidates_considered, 1);
        assert_eq!(first.below_threshold, 1);
        assert_eq!(first.suppressed_duplicates, 0);
        assert!(first.dreamed_tunnel_pairs.is_empty());
        assert!(first_sink.batches.is_empty());
        let still_retired = coord.all_tunnels(handle).expect("still retired");
        assert_eq!(still_retired.len(), 1);
        assert_eq!(still_retired[0].id, original.id);
        assert!(still_retired[0].is_retired());

        co_recall(coord, handle, ids, NOW_MS + 2_000);
        let mut second_sink = ObservedEstateSink::new(coord, handle, NOW_MS + 2_000);
        let second = engine.run_cycle(NOW_SECS + 2.0, "alpha-after-gate", &reader(coord, handle, NOW_SECS + 2.0), &RecallTraceRewardSource, &mut second_sink);
        assert!(second_sink.base.write_errors.is_empty(), "{:?}", second_sink.base.write_errors);
        assert_eq!(second.candidates_considered, 1);
        assert_eq!(second.below_threshold, 0);
        assert_eq!(second.suppressed_duplicates, 0);
        assert_eq!(second.dreamed_tunnel_pairs.len(), 1);
        let expected = BTreeSet::from([pair_key(&ids[0], &ids[1])]);
        assert_eq!(keys(&second.dreamed_tunnel_pairs), expected);
        assert_eq!(second_sink.batches.len(), 1);
        assert_eq!(second_sink.batches[0].len(), 1);
        assert_eq!(keys(&second_sink.batches[0]), expected);
        assert_eq!(second_sink.proposals, 0);
        let revived = coord.all_tunnels(handle).expect("revived rows");
        assert_eq!(revived.len(), 1);
        assert_eq!(revived[0].id, original.id);
        assert!(revived[0].is_dreamed() && !revived[0].is_retired());
    });
}
