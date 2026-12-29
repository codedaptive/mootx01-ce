// codechi:test zit
use super::*;

use super::support::{SPLIT, all, capture_at, capture_with_event_time, coord_with_parent};

// CK-DR-1: filing moved rooms across the split — early drawers in "study",
// later in "work" — registers high drift. The estate notices the shift.
//
// Threshold note: Laplace smoothing (ε=0.5) over a 2-bin vocabulary
// reduces the theoretical JS maximum for a 3-vs-3 disjoint partition
// from 1.0 to ~0.457 bits. A threshold of 0.3 is meaningful (well
// above zero drift) while remaining robust to the smoothing.
#[test]
fn ck_dr1_room_shift_registers_drift() {
    let (coord, h) = coord_with_parent();
    for _ in 0..3 {
        capture_at(&coord, &h, "study", 1_000);
    }
    for _ in 0..3 {
        capture_at(&coord, &h, "work", 2_000);
    }
    let out = run_drift(&coord, &h, all(), SPLIT, 3_000).expect("drift");
    assert_eq!((out.before_count, out.after_count), (3, 3));
    assert!(
        out.drift.jensen_shannon > 0.3,
        "a full room shift is high drift, got {}",
        out.drift.jensen_shannon
    );
}

// CK-DR-2: same rooms across the split — no drift.
#[test]
fn ck_dr2_stable_filing_no_drift() {
    let (coord, h) = coord_with_parent();
    capture_at(&coord, &h, "study", 1_000);
    capture_at(&coord, &h, "study", 2_000);
    let out = run_drift(&coord, &h, all(), SPLIT, 3_000).expect("drift");
    assert!(
        out.drift.jensen_shannon.abs() < 1e-5,
        "stable filing ⇒ no drift, got {}",
        out.drift.jensen_shannon
    );
}

// CK-DR-4: split on event_time, not filed_at (the event and ingest clocks differ).
// All drawers are ingested at `filed_at = 5_000` (same ingest instant).
// Their explicit event_times straddle SPLIT (1_500). The before/after
// partition must follow event_time.
#[test]
fn ck_dr4_split_uses_event_time_not_filed_at() {
    let (coord, h) = coord_with_parent();

    // Past event time — before-window via event_time even though
    // filed_at = 5_000 (after SPLIT).
    for _ in 0..3 {
        capture_with_event_time(&coord, &h, "study", 1_000, 5_000);
    }

    // Future event time — after-window via event_time.
    for _ in 0..3 {
        capture_with_event_time(&coord, &h, "work", 2_000, 5_000);
    }

    // SPLIT = 1_500; all filed_at = 5_000.
    // A filed_at split would classify every drawer as after (5_000 >= 1_500).
    // An event_time split correctly yields 3 before, 3 after.
    let out = run_drift(&coord, &h, all(), SPLIT, 10_000).expect("drift");
    assert_eq!(
        (out.before_count, out.after_count),
        (3, 3),
        "event_time split: 3 before, 3 after; filed_at split would give 0, 6"
    );
    assert!(
        out.drift.jensen_shannon > 0.3,
        "full room shift between event_time windows should be high drift, got {}",
        out.drift.jensen_shannon
    );
}

// CK-DR-5: partial-overlap vocabulary (before = {study, work},
// after = {work, lab}). Without Laplace smoothing the absent bin produces
// a degenerate distribution causing KL to go negative (Gibbs' violation).
// With smoothing KL ≥ 0 and JS ≥ 0 must hold.
#[test]
fn ck_dr5_partial_overlap_kl_non_negative() {
    let (coord, h) = coord_with_parent();

    // Before-window: two rooms.
    capture_with_event_time(&coord, &h, "study", 1_000, 5_000);
    capture_with_event_time(&coord, &h, "work",  1_000, 5_000);

    // After-window: overlaps on "work" but adds "lab", drops "study".
    capture_with_event_time(&coord, &h, "work", 2_000, 5_000);
    capture_with_event_time(&coord, &h, "lab",  2_000, 5_000);

    let out = run_drift(&coord, &h, all(), SPLIT, 10_000).expect("drift");

    // Gibbs' inequality: KL divergence must be ≥ 0 unconditionally.
    // A negative value means the histogram builder produced invalid
    // distributions (partial support without smoothing).
    assert!(
        out.drift.kl_divergence >= 0.0,
        "KL divergence must be non-negative (Gibbs); got {}",
        out.drift.kl_divergence
    );
    assert!(
        out.drift.jensen_shannon >= 0.0,
        "Jensen-Shannon must be non-negative; got {}",
        out.drift.jensen_shannon
    );
}
