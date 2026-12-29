// codechi:test rit
// first_capture_warmup.rs: seam test for the first-capture warm-up.
//
// `EstateCoordinator::open` starts the warm-up (see `first_capture_warmup` in
// src), so the first capture of unclassified content does not pay the FDC load
// in the request.
//
// The test drives the real open path and the real classifying capture
// (`capture_with_mode` with the "000" sentinel). It adds no warm-up of its
// own: it waits only for the warm-up that `open` spawned, then times the
// first capture against several later ones.
//
// Discrimination: the FDC bundle is a process global and this binary runs
// every module in one process, so the timing assertion discriminates only
// when this module runs alone (`CARGO_TEST_ARGS="first_capture_warmup::"`).
// The `has_started` assertion discriminates only when this module runs
// alone, like the timing bound: `register_estate` also starts the warm-up,
// and another module's open or hydrate in the same process may set it first.

use std::sync::Arc;
use std::time::{Duration, Instant};

use genius_locus_kit::first_capture_warmup;
use genius_locus_kit::{EstateCoordinator, WriteMode};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000;

/// Upper bound on the wait for the spawned warm-up. The load takes seconds
/// idle and up to about a minute under heavy load; ten minutes leaves room
/// for worse without hanging a broken run forever.
const WARMUP_DEADLINE: Duration = Duration::from_secs(600);

/// The first capture may cost at most this many times the median of the
/// later captures. With the warm-up the captures run level; without it the
/// first pays the whole FDC load, which is far more than 5x a later capture.
/// 5x leaves wide headroom for scheduler noise and still fails the unwarmed
/// case.
const MAX_FIRST_TO_LATER_RATIO: f64 = 5.0;

/// Absolute slack added to the ratio bound, in seconds. A later capture of a
/// few milliseconds makes a pure ratio brittle, and a loaded machine can stall
/// any single capture for a moment. The load takes seconds; the slack covers
/// that stall and still leaves a missing warm-up failing the bound.
const SLACK_SECONDS: f64 = 1.0;

/// Later captures timed for the reference. The median of several, not one
/// second capture, so one capture stalled by machine load does not move the
/// bound in either direction.
const LATER_CONTENTS: [&str; 5] = [
    "Photosynthesis converts light into chemical energy.",
    "The river carried silt down to the delta every spring.",
    "A violin has four strings tuned in perfect fifths.",
    "Granite forms when magma cools slowly underground.",
    "The library opens at nine and closes at six.",
];

fn unclassified_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "first-capture-warmup",
        LatticeAnchor::udc("000"),
        "first-capture-warmup-tests",
        "test-model-v1",
    )
}

/// After open and its warm-up, the first unclassified capture runs in the
/// same order of time as the later ones.
#[test]
fn first_capture_after_open_does_not_pay_the_classifier_load() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("first-capture-warmup-tests"), 0, 100)
        .expect("open");

    // open is the only caller of start_once on this path. Checked without
    // panicking first, so a run without the warm-up still times the
    // captures and reports the gap.
    let started = first_capture_warmup::has_started();

    let wait_start = Instant::now();
    while started && !first_capture_warmup::is_complete() {
        assert!(wait_start.elapsed() < WARMUP_DEADLINE, "warm-up did not finish within the deadline");
        std::thread::sleep(Duration::from_millis(50));
    }
    let warm_wait = wait_start.elapsed().as_secs_f64();

    let t0 = Instant::now();
    coord
        .capture_with_mode(&handle, unclassified_frame("The quick brown fox jumps over the lazy dog."), NOW, WriteMode::Regular)
        .expect("first capture");
    let first = t0.elapsed().as_secs_f64();
    let mut later: Vec<f64> = LATER_CONTENTS
        .iter()
        .map(|content| {
            let t0 = Instant::now();
            coord
                .capture_with_mode(&handle, unclassified_frame(content), NOW, WriteMode::Regular)
                .expect("later capture");
            t0.elapsed().as_secs_f64()
        })
        .collect();
    let second = later[0];
    later.sort_by(f64::total_cmp);
    let median = later[later.len() / 2];
    println!(
        "first_capture_warmup: warm-up wait {warm_wait} s, first capture {first} s, \
         second capture {second} s, median of later {median} s"
    );

    assert!(started, "open must start the FDC warm-up");
    assert!(
        first <= median * MAX_FIRST_TO_LATER_RATIO + SLACK_SECONDS,
        "first capture {first} s against later median {median} s: the classifier load was paid in the request"
    );
}
