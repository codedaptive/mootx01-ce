// codechi:test rit
//! Governor default dream-cycle session id (vector V9).
//!
//! When no `with_session_id_source` is configured, the governor mints each
//! session id with its constructor default. That default produces a
//! lowercase hyphenated UUID (8-4-4-4-12 hex), the same shape as Swift's
//! default `UUID().uuidString.lowercased()` in `AutonomicGovernor.swift`.
//! The Rust default uses `Uuid::new_v4().hyphenated().to_string()`. The
//! shape check pins lowercase hex and hyphen placement in both cycle
//! brackets, matching Swift `GovernorSessionIDTests`.
//!
//! The observation point is the estate audit trail. The cycle writes
//! `session=<id>` on its `dreamStart` and `dreamEnd` markers, so the test reads
//! the id back from the store and does not inspect governor internals.
//!
//! The shape check is hand-written because the test crate takes no regex
//! dependency. The helper has its own test, so a checker that always returns
//! true would fail.

use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use neuron_kit::autonomic_governor::AutonomicGovernor;

/// One in-memory estate, opened into the coordinator. Returns the coordinator,
/// the handle, and the raw store so the test can read the audit trail back.
fn make_estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle, Arc<dyn LocusDrawerStore>) {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("InMemoryDrawerStore::new"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("gov-default-session-test"), 0, 100)
        .expect("coord.open");
    (Arc::new(Mutex::new(coord)), handle, store)
}

/// Capture one drawer through the coordinator.
fn capture_drawer(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    content: &str,
    now: i64,
) {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "gov-default-session-test",
        "no-embedding",
    );
    let c = coord.lock().unwrap();
    c.capture(handle, frame, now).expect("capture");
}

/// Fire one external-origin scored recall. Only external recall enqueues a
/// DreamingItem, so the ALPHA gate needs this to have something to fire on.
fn fire_external_recall(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    now: i64,
) {
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    );
    let c = coord.lock().unwrap();
    c.recall_scored(handle, req, now).expect("recall_scored");
}

/// Governor with topology and pool-reduce duties disabled, and no session id
/// source configured, so the constructor default is the one under test.
fn make_default_governor(
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
) -> AutonomicGovernor {
    let pool_dir = std::path::PathBuf::from("/tmp/gov-default-session-test-pool-NONEXISTENT");
    let pool_table = std::path::PathBuf::from("/tmp/gov-default-session-test-table-NONEXISTENT.bin");
    AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        u64::MAX,
        None,
        u64::MAX,
        pool_dir,
        pool_table,
    )
}

/// `SystemTime` at epoch + `secs` seconds, so the tick reads no wall clock.
fn epoch_plus_secs(secs: u64) -> std::time::SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

/// True when `s` is `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` over lowercase hex
/// digits. Hand-written: no regex dependency. It matches the shape of Swift's
/// `UUID().uuidString.lowercased()`.
fn is_lowercase_hyphenated_uuid(s: &str) -> bool {
    let groups: Vec<&str> = s.split('-').collect();
    let expected_lengths = [8usize, 4, 4, 4, 12];
    groups.len() == expected_lengths.len()
        && groups
            .iter()
            .zip(expected_lengths)
            .all(|(group, len)| {
                group.len() == len && group.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            })
}

/// V9: a REM-ALPHA fire through `tick` with the default session source stamps
/// both brackets with the same id, and that id is a lowercase hyphenated UUID.
///
/// The fixture matches the V6 test in `governor_session_id_tests.rs`, minus the
/// injected source. `dreaming_fired` is asserted first, so a setup failure is
/// not reported as a session-id failure.
#[test]
fn default_source_stamps_lowercase_hyphenated_uuid() {
    let _guard = crate::serial::shared();
    let (coord, handle, store) = make_estate();

    let t0: i64 = 1_000_000;
    capture_drawer(&coord, &handle, "REM-ALPHA content A", t0);
    capture_drawer(&coord, &handle, "REM-ALPHA content B", t0);
    fire_external_recall(&coord, &handle, t0);

    let mut gov = make_default_governor(Arc::clone(&coord), handle.clone());
    let report = gov.tick(epoch_plus_secs(31));
    assert!(
        report.dreaming_fired,
        "setup: pending item + timer due must fire REM-ALPHA through tick",
    );

    let events = store.audit_events(None, 1_000).expect("audit_events read");
    let reasons: Vec<String> = events
        .iter()
        .filter(|e| matches!(e.verb.as_str(), "dreamStart" | "dreamEnd"))
        .map(|e| e.reason.clone().unwrap_or_default())
        .collect();

    assert_eq!(reasons.len(), 2, "both dream brackets must be written; got {reasons:?}");
    for reason in &reasons {
        let id = reason
            .strip_prefix("session=")
            .unwrap_or_else(|| panic!("bracket reason must start with session=; got '{reason}'"));
        assert!(
            is_lowercase_hyphenated_uuid(id),
            "default session id must be a lowercase hyphenated UUID (8-4-4-4-12 hex), \
             as Swift's UUID().uuidString.lowercased() produces; got '{id}'"
        );
    }
    assert_eq!(
        reasons[0], reasons[1],
        "dreamStart and dreamEnd must carry the same session id"
    );
}

/// Guards the shape checker. It must accept the canonical form and reject the
/// unhyphenated form, along with uppercase and
/// wrong-group-length inputs. Without this, the V9 assertion could pass on a
/// checker that accepts everything.
#[test]
fn shape_checker_accepts_canonical_and_rejects_near_misses() {
    assert!(is_lowercase_hyphenated_uuid("0f8fad5b-d9cb-469f-a165-8c0b7b8e3c21"));
    assert!(!is_lowercase_hyphenated_uuid("0f8fad5bd9cb469fa1658c0b7b8e3c21"), "unhyphenated");
    assert!(!is_lowercase_hyphenated_uuid("0F8FAD5B-D9CB-469F-A165-8C0B7B8E3C21"), "uppercase");
    assert!(!is_lowercase_hyphenated_uuid("0f8fad5b-d9cb-469f-a165-8c0b7b8e3c2"), "short last group");
    assert!(!is_lowercase_hyphenated_uuid("gov-1"), "the injected test source form");
}
