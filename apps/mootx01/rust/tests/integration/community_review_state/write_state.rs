// Kept whole under the small-files conversion: one behaviour's tests, under 300 lines.
//! `CommunityReviewCoordinator::write_state`: the file it leaves, its key
//! order, and a rewrite.
//!
//! Integration group: it writes review-state.json in a temporary directory
//! and reads the file back.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use mootx01_cli::community::review::CommunityReviewCoordinator;
use mootx01_cli::test_support::community::review::{CommunityReviewCoordinatorTestAccess, PersistedReviewState};
use mootx01_cli::test_support::community::review::PersistedSession;
use mootx01_cli::test_support::community::review::*;
use mootx01_cli::review::ReviewKind;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use serde_json::json;

fn session(kind: &str, applied: &[&str]) -> PersistedSession {
    PersistedSession {
        applied_action_ids: applied.iter().map(|id| id.to_string()).collect(),
        completed_at: None,
        completion_state: "inProgress".into(),
        completion_summary: None,
        generated_at: "2026-08-23T09:00:00.000Z".into(),
        kind: kind.into(),
        resolved_group_ids: vec![],
        reversed_action_ids: vec![],
        source_estate_state: "sha256:x:1".into(),
    }
}

fn state(entries: &[(&str, PersistedSession)]) -> PersistedReviewState {
    PersistedReviewState {
        sessions: entries.iter().map(|(key, s)| (key.to_string(), s.clone())).collect(),
    }
}

fn coordinator(dir: &Path) -> CommunityReviewCoordinator {
    CommunityReviewCoordinator::new(Arc::new(FakeEstate::default()), dir.to_path_buf(), Arc::new(|| 0))
}

#[cfg(unix)]
struct ReadOnlyLayout(std::path::PathBuf);

#[cfg(unix)]
impl ReadOnlyLayout {
    fn new(path: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o500)).unwrap();
        Self(path.to_path_buf())
    }
}

#[cfg(unix)]
impl Drop for ReadOnlyLayout {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn review_session_failed_write_is_blocked() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let _read_only = ReadOnlyLayout::new(f._dir.path());
    assert_eq!(sc(f.coordinator.review_session(ReviewKind::Morning, &unlock())), json!({"outcome":"blocked","reason":"unexpected-failure"}));
}

#[cfg(unix)]
#[test]
fn apply_action_failed_write_is_failed() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    let _read_only = ReadOnlyLayout::new(f._dir.path());
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), json!({"outcome":"failed","reason":"unexpected-failure"}));
}

#[cfg(unix)]
#[test]
fn reverse_action_failed_write_is_failed() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock()))["outcome"], "applied");
    let _read_only = ReadOnlyLayout::new(f._dir.path());
    assert_eq!(sc(f.coordinator.reverse_action(a, s, &unlock())), json!({"outcome":"failed","reason":"unexpected-failure"}));
}

#[cfg(unix)]
#[test]
fn resolve_duplicate_failed_write_is_failed() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    let _read_only = ReadOnlyLayout::new(f._dir.path());
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"failed","reason":"unexpected-failure"}));
}

#[cfg(unix)]
#[test]
fn complete_session_failed_write_is_failed() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let s = id(&f.session(ReviewKind::Morning, &unlock())["id"]);
    let _read_only = ReadOnlyLayout::new(f._dir.path());
    assert_eq!(sc(f.coordinator.complete_session(s, &unlock())), json!({"outcome":"failed","reason":"unexpected-failure"}));
}

#[cfg(unix)]
#[test]
fn write_state_failed_write_returns_error_when_layout_is_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let _read_only = ReadOnlyLayout::new(dir.path());
    assert!(coordinator(dir.path()).write_state(&state(&[])).is_err());
}

#[test]
fn write_leaves_the_sidecar_with_sorted_keys_that_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let c = coordinator(dir.path());
    let written = state(&[("b@scope", session("weekly", &[])), ("a@scope", session("morning", &["x"]))]);
    c.write_state(&written).unwrap();

    let text = fs::read_to_string(dir.path().join("review-state.json")).unwrap();
    assert_eq!(
        text,
        r#"{
  "sessions": {
    "a@scope": {
      "appliedActionIDs": [
        "x"
      ],
      "completionState": "inProgress",
      "generatedAt": "2026-08-23T09:00:00.000Z",
      "kind": "morning",
      "resolvedGroupIDs": [],
      "reversedActionIDs": [],
      "sourceEstateState": "sha256:x:1"
    },
    "b@scope": {
      "appliedActionIDs": [],
      "completionState": "inProgress",
      "generatedAt": "2026-08-23T09:00:00.000Z",
      "kind": "weekly",
      "resolvedGroupIDs": [],
      "reversedActionIDs": [],
      "sourceEstateState": "sha256:x:1"
    }
  }
}"#
    );
    assert_eq!(c.read_state(), state(&[("a@scope", session("morning", &["x"])), ("b@scope", session("weekly", &[]))]));
}

#[test]
fn write_leaves_no_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    coordinator(dir.path()).write_state(&state(&[("a@scope", session("morning", &[]))])).unwrap();
    assert!(dir.path().join("review-state.json").exists());
    assert!(!dir.path().join("review-state.json.tmp").exists());
}

#[test]
fn second_write_replaces_the_first() {
    let dir = tempfile::tempdir().unwrap();
    let c = coordinator(dir.path());
    c.write_state(&state(&[("a@scope", session("morning", &["x"]))])).unwrap();
    c.write_state(&state(&[("b@scope", session("weekly", &[]))])).unwrap();

    let sessions = c.read_state().sessions;
    assert_eq!(sessions.keys().collect::<Vec<_>>(), vec!["b@scope"]);
    assert_eq!(sessions["b@scope"].kind, "weekly");
    assert!(!fs::read_to_string(dir.path().join("review-state.json")).unwrap().contains("a@scope"));
}
