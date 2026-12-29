// codechi:test zit
use super::support::*;

// --- recall internal-read failure surfacing ---
//
// A failed internal read (live_rows / room-fingerprints / room-drawer /
// bitmap-eval) must be DISTINGUISHABLE from a genuine-empty estate: it
// names a `locus.*` stage on the stream's degraded_stages, while a genuine
// recall (empty or not) names none. The fault is injected via the Estate
// single-use seam (available under cfg(test)).

/// Seed an estate with one hasVoice drawer in room r1 so the
/// fingerprint-pruning path visits a surviving room.
fn seeded_voice_estate() -> Estate {
    let estate = make_estate();
    let mut voice = CaptureFrame::new(
        "v", CaptureChannel::Typed, "r1",
        LatticeAnchor::udc("5"), "alice", "test-v1",
    );
    voice.feature_flags = DrawerFeatureFlags::HAS_VOICE;
    estate.capture(voice, 1_700_000_001).unwrap();
    estate
}

#[test]
fn recall_genuine_empty_has_no_degraded_stage() {
    // Empty estate, no fault armed → empty result, NO degraded stage.
    let estate = make_estate();
    let stream = estate.recall(RecallFrame::new(vec![]), 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert!(rows.is_empty());
    assert!(stages.is_empty(), "genuine-empty estate must record no degraded stage");
}

#[test]
fn recall_success_has_no_degraded_stage() {
    let estate = seeded_voice_estate();
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE), Filter::Unconfirmed];
    let stream = estate.recall(RecallFrame::new(chain), 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert_eq!(rows.len(), 1);
    assert!(stages.is_empty());
}

#[test]
fn recall_live_rows_failure_surfaced() {
    // Empty filter chain → non-pruning bounded scan (live_rows path).
    let estate = seeded_voice_estate();
    estate.set_test_force_internal_read_error(Some(
        crate::estate::RecallInternalRead::LiveRows));
    let stream = estate.recall(RecallFrame::new(vec![]), 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert!(rows.is_empty(), "failed scan yields no rows");
    assert_eq!(stages, vec!["locus.liveRows.readFailed".to_string()],
        "a FAILED scan is distinguishable from a genuine-empty estate");
}

#[test]
fn recall_room_fingerprints_failure_surfaced() {
    let estate = seeded_voice_estate();
    estate.set_test_force_internal_read_error(Some(
        crate::estate::RecallInternalRead::RoomFingerprints));
    // Prunable filter → fingerprint-pruning path (room_level_fingerprints).
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE), Filter::Unconfirmed];
    let stream = estate.recall(RecallFrame::new(chain), 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert!(rows.is_empty());
    assert_eq!(stages, vec!["locus.roomFingerprints.readFailed".to_string()]);
}

#[test]
fn recall_room_drawer_read_failure_surfaced() {
    let estate = seeded_voice_estate();
    estate.set_test_force_internal_read_error(Some(
        crate::estate::RecallInternalRead::RoomDrawerRead));
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE), Filter::Unconfirmed];
    let stream = estate.recall(RecallFrame::new(chain), 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert!(rows.is_empty(), "a failed surviving-room read yields no rows for that room");
    assert_eq!(stages, vec!["locus.roomDrawerRead.readFailed".to_string()]);
}

#[test]
fn recall_bitmap_eval_failure_surfaced() {
    let estate = seeded_voice_estate();
    estate.set_test_force_internal_read_error(Some(
        crate::estate::RecallInternalRead::BitmapEval));
    let stream = estate.recall(RecallFrame::new(vec![]), 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert!(rows.is_empty());
    assert_eq!(stages, vec!["locus.bitmapEval.failed".to_string()]);
}

#[test]
fn recall_fault_seam_is_single_use() {
    let estate = seeded_voice_estate();
    estate.set_test_force_internal_read_error(Some(
        crate::estate::RecallInternalRead::LiveRows));

    let first = estate.recall(RecallFrame::new(vec![]), 1_700_000_010);
    let (_r1, s1) = first.collect_all_with_degraded();
    assert_eq!(s1, vec!["locus.liveRows.readFailed".to_string()]);

    // Seam consumed — next recall is a normal, successful read.
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE), Filter::Unconfirmed];
    let second = estate.recall(RecallFrame::new(chain), 1_700_000_011);
    let (r2, s2) = second.collect_all_with_degraded();
    assert_eq!(r2.len(), 1);
    assert!(s2.is_empty());
}

// --- trace-WRITE failure is fail-closed (rows still returned) ---
//
// The trace write fires AFTER reads + eval succeed and ONLY when the caller
// opts in via trace_limit on a non-empty result. A forced `TraceWrite` fault
// must therefore yield a POPULATED result WITH the `recall.trace_write_failed`
// stage — proving recall stays non-throwing (spec § 7.8.1) while a dropped
// trace (the reward sweep's missing input) is observable, not silent.

#[test]
fn recall_trace_write_failure_surfaced_rows_still_returned() {
    let estate = seeded_voice_estate();
    estate.set_test_force_internal_read_error(Some(
        crate::estate::RecallInternalRead::TraceWrite));
    // trace_limit opts the caller into the reward cycle so the write runs.
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE), Filter::Unconfirmed];
    let mut frame = RecallFrame::new(chain);
    frame.trace_limit = Some(5);
    let stream = estate.recall(frame, 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    // Non-throwing: the caller STILL receives its rows despite the lost trace.
    assert_eq!(rows.len(), 1,
        "recall stays non-throwing — a trace-write fault must not empty the result");
    // The dropped trace is observable on the same degraded_stages channel.
    assert_eq!(stages, vec!["recall.trace_write_failed".to_string()],
        "a lost recall trace must be observable, not silently swallowed");
}

#[test]
fn recall_trace_write_success_records_no_stage() {
    // Healthy control: trace_limit set, write succeeds → rows, NO stage.
    let estate = seeded_voice_estate();
    let chain = vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE), Filter::Unconfirmed];
    let mut frame = RecallFrame::new(chain);
    frame.trace_limit = Some(5);
    let stream = estate.recall(frame, 1_700_000_010);
    let (rows, stages) = stream.collect_all_with_degraded();
    assert_eq!(rows.len(), 1);
    assert!(stages.is_empty(), "a clean trace write records no degraded stage");
}
