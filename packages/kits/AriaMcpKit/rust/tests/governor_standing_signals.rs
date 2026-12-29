// codechi:test rit
//! Standing-signal harness conformance for the Rust autonomic governor. The
//! suite covers:
//!
//!   - `benign_skip_when_no_scheduler_registered`
//!   - `registered_defaults_make_signal_tick_fire`
//!   - `governor_tick_drives_queryable_emission`
//!
//! Plus a deterministic cadence assertion: an interval signal is due on
//! its first evaluation and ticks exactly once per interval boundary (the
//! scheduler's `isDue` interval contract).
//!
//! # Why the scheduler lives in the governor
//!
//! The Rust standing-signal scheduler ENGINE (`SerialLaneScheduler`,
//! `CoordinatorDispatcher`, six signals per `default_standing_signal_names()`)
//! lives in GLK Rust with its own parity gate
//! (`genius_locus_kit/tests/scheduler_parity.rs`). This suite covers the
//! HARNESS: the governor OWNING a scheduler, REGISTERING signals into it, and
//! TICKING it on the governor cadence.
//!
//! # Determinism
//!
//! Every test injects `now` as `UNIX_EPOCH + Duration` — no wall-clock read in
//! the assertion path, the same contract as the daemon-cadence tests in
//! `autonomic_governor_tests.rs`.

use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use crate::hermetic_governor::hermetic_governor;
use crate::scratch::ScratchDir;

use neuron_kit::autonomic_governor::AutonomicGovernor;
use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::{
    default_standing_signal_names, SchedulerConcurrencyPolicy as ConcurrencyPolicy,
    SchedulerDiagnosticReport as DiagnosticReport, SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalSpec as SignalSpec,
    SchedulerSignalTrigger as SignalTrigger,
};

/// Build a governor over a fresh in-memory estate. The registry's
/// `new_inmemory` wires a `VectorStore` for the default estate, so
/// `register_default_standing_signals` finds a store (the live-path
/// precondition).
///
/// Returns the pool's `ScratchDir` first. The caller binds it for the whole test,
/// so the pool directory outlives the governor that writes to it; the tuple
/// pattern drops later bindings first, so the governor is gone before the
/// directory is removed.
fn make_governor() -> (ScratchDir, AutonomicGovernor, EstateRegistry) {
    let registry = EstateRegistry::new_inmemory();
    let (scratch, governor) = hermetic_governor(&registry);
    (scratch, governor, registry)
}

// MARK: - Benign skip

/// With no scheduler registered, a governor tick benign-skips the
/// standing-signal scheduler — `signals_ticked == false`, never an error.
#[test]
fn gss1_benign_skip_when_no_scheduler_registered() {
    let (_scratch, mut governor, _registry) = make_governor();
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(3_000_000));
    assert!(
        !report.signals_ticked,
        "no scheduler registered → signals_ticked must be false (benign skip)"
    );
    assert_eq!(
        governor.open_signal_count(),
        0,
        "no signals registered before any registration call"
    );
}

// MARK: - Registered defaults make the tick fire

/// Registering the six default standing signals makes a governor tick
/// drive the scheduler — `signals_ticked` is true and every default signal is
/// present in the status report.
#[test]
fn gss2_registered_defaults_make_signal_tick_fire() {
    let (_scratch, mut governor, _registry) = make_governor();
    // Register at t=1 s so interval triggers schedule their first run relative
    // to a known instant (the scheduler stamps last_run_at at registration).
    // All injected cycles are None → no-op defaults. Live closures are threaded
    // via runtime.rs in the resident path.
    let registered = governor
        .register_default_standing_signals(
            "minilm-v6",
            UNIX_EPOCH + Duration::from_secs(1),
            None, // hunt_cycle
            None, // anomaly_cycle
            None, // span_encode_cycle
            None, // fact_extraction_cycle
            None, // consolidation_cycle (preference-gated; absent here)
            None, // contradiction_sweep_cycle (preference-gated; absent here)
            None, // maintenance_cycle (preference-gated; absent here)
            None, // decay_cycle (preference-gated; absent here)
            None, // by_reference_cycle (preference-gated; absent here)
            None, // fold_cycle (preference-gated; absent here)
            None, // training_cycle (preference-gated; absent here)
            None, // tournament_cycle (preference-gated; absent here)
        )
        .expect("in-memory estate has a registered VectorStore → registration succeeds");

    // Parity: the registered count matches the GLK default-signal roster.
    assert_eq!(
        registered.len(),
        default_standing_signal_names().len(),
        "registered default count must match GLK default_standing_signal_names"
    );

    // Tick well past every default's first-due window.
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(20_000_000));
    assert!(
        report.signals_ticked,
        "signal_tick must fire once a scheduler is registered (no benign skip on the live path)"
    );

    // Every interval signal is due on first evaluation (no prior run), so the
    // scheduler ran them — last_run_at is set on at least one.
    let reports = governor.signal_status();
    assert!(
        reports.iter().any(|r| r.last_run_at_nanos.is_some()),
        "the scheduler must have run the registered signals on the tick"
    );
}

// MARK: - Governor tick drives a queryable emission

/// A diagnostic emission produced by a registered signal on a governor
/// tick is queryable afterward through `signal_status`. Uses a custom
/// diagnostic-emitting signal for a deterministic, estate-data-independent
/// emission (the production propose/associate signals emit only when their
/// estate scan finds candidates).
#[test]
fn gss3_governor_tick_drives_queryable_emission() {
    let (_scratch, mut governor, _registry) = make_governor();
    let probe = SignalSpec {
        name: "op3-emission-probe".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(30),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![SignalEmission::Diagnostic(DiagnosticReport {
                title: "op3.probe".into(),
                detail: "emission proof".into(),
                observed_at_nanos: ctx.now_nanos,
            })]
        }),
    };
    let _id = governor.register_standing_signal(probe, UNIX_EPOCH + Duration::from_secs(1));

    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(21_000_000));
    assert!(report.signals_ticked);

    let reports = governor.signal_status();
    let probe_report = reports
        .iter()
        .find(|r| r.name == "op3-emission-probe")
        .expect("the registered probe signal must appear in status");
    // The emission was applied and recorded — queryable after the tick.
    assert!(
        probe_report.emission_count >= 1,
        "the probe's emission must be counted after the tick"
    );
    assert_eq!(
        probe_report.recent_diagnostics.len(),
        1,
        "the diagnostic emission must be recorded in recent_diagnostics"
    );
    assert_eq!(probe_report.recent_diagnostics[0].title, "op3.probe");
}

// MARK: - Interval cadence parity

/// An interval signal registered at t=1 s fires on its first tick past
/// the interval and again only after another full interval elapses — the same
/// `isDue` interval contract the GLK `scheduler_parity` gate checks, driven
/// through the governor tick. Deterministic injected `now`.
#[test]
fn gss4_interval_signal_fires_once_per_interval_through_governor() {
    let (_scratch, mut governor, _registry) = make_governor();
    // 30-second interval.
    let spec = SignalSpec {
        name: "cadence-probe".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(30),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![SignalEmission::Diagnostic(DiagnosticReport {
                title: "cadence".into(),
                detail: "fire".into(),
                observed_at_nanos: ctx.now_nanos,
            })]
        }),
    };
    governor.register_standing_signal(spec, UNIX_EPOCH + Duration::from_secs(1));

    // Tick at t=2 s — interval (30 s) NOT elapsed since registration at t=1 s.
    governor.tick(UNIX_EPOCH + Duration::from_secs(2));
    let after_early = governor.signal_status()[0].emission_count;
    assert_eq!(after_early, 0, "must not fire before the 30 s interval elapses");

    // Tick at t=32 s — one full interval elapsed since registration → fires once.
    governor.tick(UNIX_EPOCH + Duration::from_secs(32));
    let after_first = governor.signal_status()[0].emission_count;
    assert_eq!(after_first, 1, "must fire exactly once at the first interval boundary");

    // Tick again at t=40 s — < 30 s since the t=32 fire → no new fire.
    governor.tick(UNIX_EPOCH + Duration::from_secs(40));
    let after_within = governor.signal_status()[0].emission_count;
    assert_eq!(after_within, 1, "must not re-fire within the same interval");

    // Tick at t=70 s — another full interval since t=32 → fires again.
    governor.tick(UNIX_EPOCH + Duration::from_secs(70));
    let after_second = governor.signal_status()[0].emission_count;
    assert_eq!(after_second, 2, "must fire again at the next interval boundary");
}
