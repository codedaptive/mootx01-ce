// codechi:test rit
//! The dream bracket markers carry the later of the cycle instant and the
//! estate clock.
//!
//! `run_one_dreaming_cycle_with_after_open` takes the cycle instant from its caller in epoch
//! seconds. The `dreamStart` and `dreamEnd` audit markers are stamped through
//! the estate clock, which never runs backward (LocusKit `estate_clock`), so
//! each marker's `hlc.physical_time` is the later of the instant in
//! milliseconds and the clock. Each row runs on its own fresh estate:
//! - ahead: an instant past every stamp the run makes is carried exactly,
//!   millisecond fraction included, so a wall-clock stamp or an instant cut to
//!   whole seconds fails;
//! - behind: an instant before the seed open's stamps is not carried; each
//!   marker is no earlier than the wall clock read just before that open.
//!
//! Rust-only in this zone: the Swift one-shot runner is mootx01's
//! `DreamCommand` (apps/mootx01/Sources/mootx01/Commands/DreamCommand.swift),
//! outside this zone.
//!
//! # Isolation
//!
//! The test runs in a fresh child (`crate::reexec`) because it sets the
//! process-wide estate catalog configuration override, which every registry
//! constructor reads.

use std::time::{SystemTime, UNIX_EPOCH};

use aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open;
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::scratch::ScratchDir;

/// The instant the seed captures and recall use, before the cycle.
const SEED_MILLIS: i64 = 1_700_000_000_000;

/// The dream session id the caller mints.
const SESSION_ID: &str = "7a6b5c4d-3e2f-4a1b-9c8d-7e6f5a4b3c2d";

/// Two captures and one external recall, so the dreaming queue holds one
/// item and the ALPHA cycle (the one that writes the markers) runs.
fn seed_dreaming_queue(registry: &EstateRegistry) {
    let capture = |content: &str| {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "dream-marker-room",
            LatticeAnchor::udc("000"),
            "dream-marker-test",
            "test-model-v1",
        );
        registry.coord.lock().unwrap()
            .capture(&registry.default.handle, frame, SEED_MILLIS)
            .expect("seed capture must succeed");
    };
    capture("dream-marker-alpha");
    capture("dream-marker-beta");
    let request = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    );
    registry.coord.lock().unwrap()
        .recall_scored(&registry.default.handle, request, SEED_MILLIS)
        .expect("seed recall_scored must succeed");
}

/// Seeds a fresh estate, runs one cycle at `cycle_secs`, and returns the wall
/// clock read just before the seed open (epoch ms) with each marker verb's stamps.
fn run_cycle_on_fresh_estate(cycle_secs: f64) -> (i64, [Vec<i64>; 2]) {
    let scratch = ScratchDir::new("aria_mcp_dream_marker_instant");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let open_wall_millis = i64::try_from(
        SystemTime::now().duration_since(UNIX_EPOCH).expect("wall clock after the epoch").as_millis(),
    ).expect("wall clock fits i64 milliseconds");
    let registry = EstateRegistry::new_sqlite(&path, "dream-marker-owner")
        .expect("new_sqlite must succeed on a fresh path");
    seed_dreaming_queue(&registry);
    drop(registry);

    let result = run_one_dreaming_cycle_with_after_open(
        &path, "dream-marker-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext(),
        cycle_secs, SESSION_ID, || Ok(()),
    )
    .expect("run_one_dreaming_cycle_with_after_open must not error on a seeded estate");
    assert!(result.cycle_ran, "setup: the seeded queue must run the cycle");

    let reopened = EstateRegistry::new_sqlite_with(&path, "dream-marker-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("the estate must reopen after the run");
    let coord = reopened.coord.lock().expect("coordinator lock");
    let events = coord.audit_events(&reopened.default.handle, None, 1_000).expect("audit_events read");
    let stamps = |verb: &str| events.iter().filter(|e| e.verb == verb).map(|e| e.hlc.physical_time).collect();
    (open_wall_millis, [stamps("dreamStart"), stamps("dreamEnd")])
}

#[test]
fn dream_cycle_markers_carry_the_later_of_the_cycle_instant_and_the_estate_clock() {
    if crate::reexec::run_in_child() {
        return;
    }
    // (row, cycle instant in epoch seconds, the same instant in epoch ms, instant ahead of the clock)
    let rows: [(&str, f64, i64, bool); 2] = [
        ("ahead", 4_000_000_000.25, 4_000_000_000_250, true),
        ("behind", 1_700_000_000.25, 1_700_000_000_250, false),
    ];
    for (row, cycle_secs, cycle_millis, ahead) in rows {
        assert_eq!(substrate_types::epoch_millis::epoch_millis_from_secs(cycle_secs), cycle_millis,
            "{row}: fixture: the expected milliseconds are the cycle instant's");
        let (open_wall_millis, markers) = run_cycle_on_fresh_estate(cycle_secs);
        for (verb, stamps) in ["dreamStart", "dreamEnd"].iter().zip(&markers) {
            assert_eq!(stamps.len(), 1, "{row}: one ALPHA run writes exactly one {verb} marker: {stamps:?}");
            if ahead {
                assert_eq!(stamps[0], cycle_millis, "{row}: {verb} carries the cycle instant in milliseconds");
            } else {
                assert_ne!(stamps[0], cycle_millis, "{row}: {verb} does not carry an instant behind the estate clock");
                assert!(stamps[0] >= open_wall_millis,
                    "{row}: {verb} at {} is earlier than the wall clock {open_wall_millis} read before the open", stamps[0]);
            }
        }
    }
}
