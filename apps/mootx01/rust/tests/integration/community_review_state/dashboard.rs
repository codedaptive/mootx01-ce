//! CommunityReviewCoordinator::dashboard: the three kinds' modes, read from the
//! sidecar alone.
//!
//! Integration group: the coordinator reads and writes review-state.json in a temporary layout directory.

use mootx01_cli::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use mootx01_cli::review::ReviewKind;
use serde_json::json;

#[test]
fn b1_r2_dashboard_canonical_modes_without_estate_read() {
    let f = Fixture::new(vec![]);
    *f.estate.absent.lock().unwrap() = true;
    assert_eq!(sc(f.coordinator.dashboard(&unlock())), json!({"modes":[{"kind":"morning","status":"due"},{"kind":"endOfDay","status":"due"},{"kind":"weekly","status":"due"}]}));
    assert_eq!(*f.estate.reads.lock().unwrap(), 0);
}
#[test]
fn b1_r3_dashboard_reflects_in_progress() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let session = f.session(ReviewKind::Morning, &unlock());
    assert_eq!(sc(f.coordinator.dashboard(&unlock()))["modes"][0], json!({"kind":"morning","status":"inProgress","sessionID":session["id"]}));
}
#[test]
fn dashboard_reencodes_completed_at_and_shows_unparseable_as_available() {
    let f = Fixture::new(vec![]);
    seed_sidecar(&f, json!({
        format!("{OLD}@16"): stored_session("morning", "2026-08-23T09:00:00Z"),
        format!("{NEW}@16"): stored_session("endOfDay", "yesterday"),
    }));
    let modes = sc(f.coordinator.dashboard(&unlock()))["modes"].clone();
    assert_eq!(modes[0], json!({"kind":"morning","status":"completed","receipt":{"sessionID":"abcdef00-0000-4000-8000-000000000001","completedAt":"2026-08-23T09:00:00.000Z","summary":"Morning review completed."}}));
    assert_eq!(modes[1], json!({"kind":"endOfDay","status":"available"}));
}
