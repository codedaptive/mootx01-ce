// codechi:test rit
//! governor_injected_clock_tests.rs — the AutonomicGovernor reads wall time through an injected clock.
//!
//! Port of the Swift `clock: () -> Date` seam (AutonomicGovernor.swift:219), scope 1a of the
//! neuron-determinism order. The contract these tests pin:
//!
//! - `with_clock(clock)` is an additive builder. The default clock is `SystemTime::now`, and no
//!   public constructor gains a parameter.
//! - `run_loop_with_before_tick` reads the clock once per iteration and passes that one value to
//!   both `before_tick` and `tick`.
//! - `maintenance_category_cycle` captures the clock and derives its epoch seconds from it, so the
//!   maintenance reader cutoff and the sink row stamps see the injected instant.
//!
//! The R1 and R2 tests install a clock fixed at `UNIX_EPOCH + 1_700_000_000 s`. The wall clock is in
//! 2026, so a read of the wall clock fails the assertions and cannot pass by accident.
//!
//! The R3 tests (R-221, R-226) install the 2026 cycle instant, sub-second part included, and read the stored
//! times back in epoch milliseconds. They run through the governor because the seconds-to-milliseconds
//! conversion lives there.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::diary_entry::DiaryEntry;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::dreaming_cycle::{DreamingPolicy, DreamingPolicyStore};
use neuron_kit::estate_manifest_policy_store::EstateManifestDreamingPolicyStore;
use neuron_kit::governor_topology_sink::GovernorTopologySink;

/// The instant every R1 and R2 test injects, in whole Unix epoch seconds (2023-11-14T22:13:20Z).
const FIXED_EPOCH_SECS: u64 = 1_700_000_000;

/// The same instant as `FIXED_EPOCH_SECS`, in epoch milliseconds: the unit the sink stores (R-221).
const FIXED_EPOCH_MS: i64 = FIXED_EPOCH_SECS as i64 * 1_000;

/// Topology cadence passed to the fixture. The topology duty fires on the first tick regardless of
/// cadence (there is no prior snapshot), so this value does not change what these tests observe.
const TOPOLOGY_CADENCE_MS: u64 = 300_000;

/// The instant every test in this file injects.
fn fixed_time() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(FIXED_EPOCH_SECS)
}

/// The clock every test installs: returns `fixed_time()` on every call.
///
/// A constant rather than a call counter, so an assertion about the instant does not depend on how
/// many times the implementation happens to read the clock.
fn fixed_clock() -> Arc<dyn Fn() -> SystemTime + Send + Sync> {
    Arc::new(fixed_time)
}

/// Whole Unix epoch seconds of `t`, for failure messages that are readable at a glance.
fn epoch_secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH)
        .expect("test time is after the epoch")
        .as_secs()
}

/// Pool artifacts a governor fixture points at inside `temp_dir()`. Removed on drop, so the files
/// go away on every exit path: a normal return, a failed assertion, or a panic.
struct FixturePaths {
    pool_dir: PathBuf,
    pool_table: PathBuf,
}

impl Drop for FixturePaths {
    fn drop(&mut self) {
        // Best effort: the governor creates these lazily, so either path may be absent, and a
        // cleanup error must not hide the assertion that is unwinding.
        let _ = std::fs::remove_dir_all(&self.pool_dir);
        let _ = std::fs::remove_file(&self.pool_table);
    }
}

/// The store's open instant for the R3 enrichment-audit test: 2026-01-01T00:00:00.000Z, in epoch
/// milliseconds. It sits 72 days before `CYCLE_MS`, so a stamp taken from the cycle is visibly later.
const OPEN_MS: i64 = 1_767_225_600_000;

/// The R3 cycle instant, in epoch milliseconds, sub-second part included: 2026-03-14T15:09:26.535Z.
const CYCLE_MS: i64 = 1_773_500_966_535;

/// Everything an R3 test reads or drives: the governor, the store and coordinator it runs over, the
/// estate handle, and the path guard. The guard must stay alive while the governor uses the files.
struct Governed {
    governor: AutonomicGovernor,
    store: Arc<dyn LocusDrawerStore>,
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    _paths: FixturePaths,
}

/// Build a governor over a fresh in-memory estate opened at `open_ms` (epoch milliseconds).
///
/// Uses `new_for_testing_with_pool`, which takes the topology sink and the pool paths directly:
/// no process-global env var is set, and the real user pool is never read or written. The clock is
/// not installed here. Each test chains `.with_clock(...)` itself so the builder under test is
/// visible in the test body.
///
/// `dreaming_policy`, when given, is saved to the estate manifest before the governor is built,
/// because the governor loads the dreaming policy once, at construction.
///
/// The returned path guard must stay bound for the whole test: dropping it early deletes the pool
/// files.
fn build_governed(
    label: &str,
    topology_sink: Option<Box<dyn GovernorTopologySink>>,
    open_ms: i64,
    dreaming_policy: Option<DreamingPolicy>,
) -> Governed {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(open_ms, None).expect("store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new(label), 0, 100)
        .expect("open");
    if let Some(policy) = dreaming_policy {
        let mut policy_store = EstateManifestDreamingPolicyStore::new(&coord, handle);
        policy_store.save_policy(policy);
    }
    let coord = Arc::new(Mutex::new(coord));

    // Tests in this file run in parallel inside one process, so the PID alone would hand two
    // governors the same pool paths. A per-call counter keeps each test's paths distinct.
    static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
    let pid = std::process::id();
    let fixture = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
    let pool_dir: PathBuf =
        std::env::temp_dir().join(format!("governor-clock-pool-{pid}-{fixture}"));
    let pool_table: PathBuf =
        std::env::temp_dir().join(format!("governor-clock-table-{pid}-{fixture}.bin"));
    let paths = FixturePaths {
        pool_dir: pool_dir.clone(),
        pool_table: pool_table.clone(),
    };

    // Pool-reduce cadence 0 fires the reducer on every tick, the production default. Passed
    // explicitly so this file does not depend on the environment.
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coord),
        handle.clone(),
        TOPOLOGY_CADENCE_MS,
        topology_sink,
        0,
        pool_dir,
        pool_table,
    );
    Governed {
        governor,
        store,
        coord,
        handle,
        _paths: paths,
    }
}

/// Build a governor over a fresh estate opened at epoch 0, with no dreaming policy saved. The R1
/// and R2 tests use this; see `build_governed`.
fn build_governor(
    label: &str,
    topology_sink: Option<Box<dyn GovernorTopologySink>>,
) -> Governed {
    build_governed(label, topology_sink, 0, None)
}

/// Topology sink that keeps the `now_epoch_secs` of every snapshot write.
///
/// The governor owns the boxed sink, so the recorded values live behind an `Arc` that the test
/// keeps. The test cannot reach the sink itself after the run.
struct RecordingTopologySink {
    write_times: Arc<Mutex<Vec<f64>>>,
}

impl GovernorTopologySink for RecordingTopologySink {
    fn write_topology_snapshot(
        &self,
        _estate_id: &str,
        now_epoch_secs: f64,
        _payload: &str,
        _fingerprint: &str,
    ) -> Result<(), String> {
        self.write_times
            .lock()
            .expect("write_times lock")
            .push(now_epoch_secs);
        Ok(())
    }

    fn load_topology_fingerprint(&self, _estate_id: &str) -> Option<String> {
        None
    }

    fn is_monitoring_enabled(&self) -> bool {
        true
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// R1: the run loop hands the injected instant to the before-tick hook
// ──────────────────────────────────────────────────────────────────────────────

/// R1: `run_loop_with_before_tick` passes the before-tick hook the injected instant.
///
/// The hook records the `SystemTime` it receives, then calls `stop()` on the governor. Stopping
/// from inside the hook is the pattern `stop_lets_running_duty_finish` already uses. The loop then
/// runs one iteration: it passes the stop check, runs the hook, runs the tick, and exits at the next
/// stop check. The length check pins that single iteration.
#[test]
fn before_tick_receives_the_injected_clock_instant() {
    let _guard = crate::serial::shared();
    let fx = build_governor("clock-r1", None);
    let mut governor = fx.governor.with_clock(fixed_clock());

    let seen: Arc<Mutex<Vec<SystemTime>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_in_hook = Arc::clone(&seen);
    governor.run_loop_with_before_tick(|gov, now| {
        seen_in_hook.lock().expect("seen lock").push(now);
        gov.stop();
        Ok(())
    });

    let seen = seen.lock().expect("seen lock");
    assert_eq!(seen.len(), 1, "the before-tick hook must run exactly once");
    assert_eq!(
        seen[0],
        fixed_time(),
        "before_tick received {} epoch secs, expected {}",
        epoch_secs(seen[0]),
        FIXED_EPOCH_SECS,
    );
}

/// R1 (tick side, an addition beyond the two vectors): `tick` receives the same injected instant.
///
/// The topology duty fires on the first tick, because no snapshot exists yet, and it passes its
/// `now_epoch_secs` to the sink. One tick therefore produces exactly one sink write, and that write
/// carries the fixed instant as epoch seconds. A wall-clock tick would write a 2026 timestamp.
#[test]
fn tick_receives_the_injected_clock_instant() {
    let _guard = crate::serial::shared();
    let write_times: Arc<Mutex<Vec<f64>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = RecordingTopologySink {
        write_times: Arc::clone(&write_times),
    };
    let fx = build_governor("clock-r1b", Some(Box::new(sink)));
    let mut governor = fx.governor.with_clock(fixed_clock());

    governor.run_loop_with_before_tick(|gov, _now| {
        gov.stop();
        Ok(())
    });

    let write_times = write_times.lock().expect("write_times lock");
    assert_eq!(
        write_times.len(),
        1,
        "one tick must produce one topology snapshot write"
    );
    assert_eq!(
        write_times[0],
        FIXED_EPOCH_SECS as f64,
        "tick's now_epoch_secs must be the injected instant"
    );
}

// ──────────────────────────────────────────────────────────────────────────────
// R2: the maintenance category cycle stamps its rows with the injected instant
// ──────────────────────────────────────────────────────────────────────────────

/// R2: the maintenance category cycle stamps its rows with the injected clock.
///
/// `maintenance_tombstone_cycle` is the public wrapper over the private `maintenance_category_cycle`.
/// Each fire reads the clock once, builds the reader and the sink from that value, and runs the
/// cycle. The cycle always writes exactly one diary entry (step 6 is unconditional). The sink stamps
/// that entry's `filed_at` and its id (`maintenance-<now>-<n>`) with the same value, so the diary
/// entry is the observable. Both must carry the injected instant in epoch milliseconds
/// (1_700_000_000_000), the unit the sink stores (R-221).
#[test]
fn maintenance_cycle_stamps_its_diary_row_with_the_injected_clock() {
    let _guard = crate::serial::shared();
    let fx = build_governor("clock-r2", None);
    let governor = fx.governor.with_clock(fixed_clock());

    let cycle = governor.maintenance_tombstone_cycle();
    cycle().expect("tombstone cycle fires against an empty estate");

    let diary = fx.store.all_diary_entries().expect("diary read");
    let cycle_entries: Vec<&DiaryEntry> = diary
        .iter()
        .filter(|entry| entry.topic == "maintenance-cycle")
        .collect();
    assert_eq!(
        cycle_entries.len(),
        1,
        "one fire must write exactly one cycle diary entry"
    );
    let entry = cycle_entries[0];
    assert_eq!(
        entry.filed_at,
        FIXED_EPOCH_MS,
        "the diary row's filed_at must be the injected instant in epoch milliseconds"
    );
    let id_prefix = format!("maintenance-{FIXED_EPOCH_MS}-");
    assert!(
        entry.id.starts_with(&id_prefix),
        "diary row id {} must carry the injected epoch in milliseconds ({id_prefix}<n>)",
        entry.id,
    );
}

// ──────────────────────────────────────────────────────────────────────────────
// R3: the governor's sinks store the cycle instant in epoch milliseconds (R-221)
//
// Each test runs one governor cycle at `CYCLE_MS` and reads back the stored time. The stored value
// is compared exactly, sub-second part included (amendment 2026-10-22, item 1). Pre-fix, the
// governor hands the sinks whole epoch seconds, so the stored value is 1_773_500_966 where the
// assertion expects 1_773_500_966_535.
// ──────────────────────────────────────────────────────────────────────────────

/// A clock that returns the instant `epoch_ms` (epoch milliseconds) on every call.
fn cycle_clock(epoch_ms: i64) -> Arc<dyn Fn() -> SystemTime + Send + Sync> {
    let instant = UNIX_EPOCH + Duration::from_millis(epoch_ms as u64);
    Arc::new(move || instant)
}

/// The external-origin recall that feeds the dreaming queue (the production ARIA boundary path).
fn external_recall_request() -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    )
}

/// Capture one drawer through the coordinator and return its id.
fn capture_drawer(coord: &EstateCoordinator, handle: &EstateHandle, content: &str, now: i64) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "clock-r3",
        "no-embedding",
    );
    coord.capture(handle, frame, now).expect("capture").id
}

/// A dreaming policy whose gates pass for one co-surfaced pair, so the cycle emits a proposal.
fn lenient_dreaming_policy() -> DreamingPolicy {
    DreamingPolicy {
        min_success_rate: 0.0,
        min_confidence: 0.0,
        min_attempts: 1,
        tick_interval_ms: 30_000,
        event_observation_threshold: 1,
        ..DreamingPolicy::default()
    }
}

/// Capture two drawers at the open instant and fire three external-origin recalls at `recall_ms`,
/// `recall_ms + 1` and `recall_ms + 2`. The dreaming queue then holds the pair for one tick. The
/// recall traces are stamped in milliseconds, so `recall_ms` must be inside the tick's reader window.
fn seed_dreaming_queue(fx: &Governed, recall_ms: i64) {
    let coord = fx.coord.lock().expect("coordinator lock");
    capture_drawer(&coord, &fx.handle, "alpha content", OPEN_MS);
    capture_drawer(&coord, &fx.handle, "beta content", OPEN_MS);
    for i in 0..3 {
        coord
            .recall_scored(&fx.handle, external_recall_request(), recall_ms + i)
            .expect("recall_scored");
    }
}

/// R3a: the dreaming cycle's diary entry carries the governor's injected instant in epoch ms.
///
/// Driven through `run_loop_with_before_tick`, the entry the resident daemon runs. The tick builds
/// the dreaming reader only when the timer is due and the queue is non-empty, so the seeded queue
/// is what makes the cycle run. The window is `[CYCLE_MS - 30 s, CYCLE_MS]`, and the recalls sit
/// one second before the cycle, inside it.
#[test]
fn dreaming_sink_stamps_diary_entry_with_cycle_instant() {
    let _guard = crate::serial::shared();
    let fx = build_governed("clock-r3-diary", None, OPEN_MS, Some(lenient_dreaming_policy()));
    seed_dreaming_queue(&fx, CYCLE_MS - 1_000);
    let mut governor = fx.governor.with_clock(cycle_clock(CYCLE_MS));

    governor.run_loop_with_before_tick(|gov, _now| {
        gov.stop();
        Ok(())
    });

    let diary = fx.store.all_diary_entries().expect("diary read");
    let cycle_entries: Vec<&DiaryEntry> = diary
        .iter()
        .filter(|entry| entry.topic == "dreaming-cycle")
        .collect();
    assert_eq!(
        cycle_entries.len(),
        1,
        "one dreaming tick must write exactly one cycle diary entry"
    );
    assert_eq!(
        cycle_entries[0].filed_at,
        CYCLE_MS,
        "the dreaming diary filed_at must be the cycle instant in epoch milliseconds"
    );
}

/// R3b: the dreamed tunnel carries the governor's injected instant in epoch ms.
#[test]
fn dreaming_sink_stamps_dreamed_tunnel_with_cycle_instant() {
    let _guard = crate::serial::shared();
    let fx = build_governed("clock-r3-dream", None, OPEN_MS, Some(lenient_dreaming_policy()));
    seed_dreaming_queue(&fx, CYCLE_MS - 1_000);
    let mut drawer_ids: Vec<String> = fx.store.all_drawers().expect("drawer read")
        .into_iter().map(|drawer| drawer.id).collect();
    drawer_ids.sort();
    assert_eq!(drawer_ids.len(), 2);
    let mut governor = fx.governor.with_clock(cycle_clock(CYCLE_MS));

    governor.run_loop_with_before_tick(|gov, _now| {
        gov.stop();
        Ok(())
    });

    let coord = fx.coord.lock().expect("coordinator lock");
    let tunnels = coord.all_tunnels(&fx.handle).expect("tunnel read");
    assert_eq!(tunnels.len(), 1, "the seeded pair must produce one tunnel");
    assert_eq!(tunnels[0].source_drawer_id.as_deref(), Some(drawer_ids[0].as_str()));
    assert_eq!(tunnels[0].target_drawer_id.as_deref(), Some(drawer_ids[1].as_str()));
    assert!(tunnels[0].is_dreamed());
    assert_eq!(tunnels[0].filed_at, CYCLE_MS, "the tunnel must carry the cycle instant in epoch milliseconds");
    assert!(coord.recall_proposals(&fx.handle).expect("proposal read").is_empty());
}

/// R3c: the maintenance cycle's diary entry carries the governor's injected instant in epoch ms.
///
/// The tombstone category, as R2 does. The cycle writes its diary entry unconditionally.
#[test]
fn maintenance_sink_stamps_diary_entry_with_cycle_instant() {
    let _guard = crate::serial::shared();
    let fx = build_governed("clock-r3-mdiary", None, OPEN_MS, None);
    let governor = fx.governor.with_clock(cycle_clock(CYCLE_MS));

    let cycle = governor.maintenance_tombstone_cycle();
    cycle().expect("tombstone cycle fires against an empty estate");

    let diary = fx.store.all_diary_entries().expect("diary read");
    let cycle_entries: Vec<&DiaryEntry> = diary
        .iter()
        .filter(|entry| entry.topic == "maintenance-cycle")
        .collect();
    assert_eq!(
        cycle_entries.len(),
        1,
        "one fire must write exactly one cycle diary entry"
    );
    assert_eq!(
        cycle_entries[0].filed_at,
        CYCLE_MS,
        "the maintenance diary filed_at must be the cycle instant in epoch milliseconds"
    );
}

/// R3d: the maintenance cycle's proposal carries the governor's injected instant in epoch ms.
///
/// The drawer is captured at the open instant, 72 days before the cycle, so the decay category sees
/// it as an aged active row (the window is 30 days). The test asserts the candidate count first, so
/// a failure here is a missing proposal and not a wrong stamp.
#[test]
fn maintenance_sink_stamps_proposal_with_cycle_instant() {
    let _guard = crate::serial::shared();
    let fx = build_governed("clock-r3-mproposal", None, OPEN_MS, None);
    capture_drawer(
        &fx.coord.lock().expect("coordinator lock"),
        &fx.handle,
        "aged content",
        OPEN_MS,
    );
    let governor = fx.governor.with_clock(cycle_clock(CYCLE_MS));

    let cycle = governor.maintenance_decay_cycle();
    let decay_candidates = cycle().expect("decay cycle fires");
    assert_eq!(
        decay_candidates, 1,
        "the drawer filed at the open instant must be a decay candidate at the cycle instant"
    );

    let proposals = fx.store.all_proposals().expect("proposal read");
    assert!(
        !proposals.is_empty(),
        "the decay category must emit a proposal for the aged drawer"
    );
    assert_eq!(
        proposals[0].filed_at,
        CYCLE_MS,
        "the maintenance proposal filed_at must be the cycle instant in epoch milliseconds"
    );
}

/// R3e: the enrichment write's audit stamp is the cycle instant, not the store's open instant.
///
/// The store opens at `OPEN_MS`, which seeds its clock there. A drawer is marked qid-pending in
/// provenance bits 36-41, the same seeding the reader's MR-8b fixture uses. The decay cycle's QID
/// retry then writes the enrichment status with actor `maintenance-daemon`. That write's audit
/// event must carry `CYCLE_MS`. Pre-fix, the sink passes the seconds value, which is below the
/// store's clock, so the store keeps the open's physical time and only advances the logical count.
///
/// Rust-only: Swift cannot open an estate at a chosen instant (K-291, R-229).
#[test]
fn maintenance_sink_stamps_enrichment_audit_with_cycle_instant() {
    let _guard = crate::serial::shared();
    let fx = build_governed("clock-r3-audit", None, OPEN_MS, None);
    let drawer_id = capture_drawer(
        &fx.coord.lock().expect("coordinator lock"),
        &fx.handle,
        "pending content",
        OPEN_MS,
    );
    // Enrichment status lives in provenance bits 36-41; 1 is qid_pending.
    let drawer = fx
        .store
        .get_drawer(&drawer_id)
        .expect("read")
        .expect("drawer");
    let pending = (drawer.provenance & !(0x3F_i64 << 36)) | (1_i64 << 36);
    fx.store
        .mutate_provenance(&drawer_id, pending, "test", None, OPEN_MS)
        .expect("mark qid pending");

    let governor = fx.governor.with_clock(cycle_clock(CYCLE_MS));
    let cycle = governor.maintenance_decay_cycle();
    cycle().expect("decay cycle fires");

    let events = fx
        .store
        .audit_events_for_row(&drawer_id)
        .expect("audit read");
    let enrichment: Vec<_> = events
        .iter()
        .filter(|e| {
            e.actor == "maintenance-daemon"
                && e.reason.as_deref() == Some("maintenance: enrichment-status retry")
        })
        .collect();
    assert_eq!(
        enrichment.len(),
        1,
        "one QID retry must write exactly one enrichment audit event"
    );
    assert_eq!(
        enrichment[0].hlc.physical_time,
        CYCLE_MS,
        "the enrichment audit stamp must be the cycle instant in epoch milliseconds, not the store's open instant"
    );
}
