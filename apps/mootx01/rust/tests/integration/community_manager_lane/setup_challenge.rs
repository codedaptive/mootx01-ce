//! `SetupChallenge`: issuing, taking, expiring and unlinking the owner-only
//! setup challenge file.
//!
//! Integration group: it writes, reads and removes the challenge file in a temporary directory.

use mootx01_cli::community::manager_lane::SetupChallenge;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::tempdir;

const FIRST: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE";
const SECOND: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI";
fn now() -> SystemTime { UNIX_EPOCH + Duration::from_secs(1_000) }
fn random() -> Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync> {
    let next = Mutex::new(1u8);
    Arc::new(move |n| { let mut v = next.lock().unwrap(); let result = vec![*v; n]; *v += 1; result })
}

#[test]
fn issue_writes_32_random_bytes_as_base64url() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    assert_eq!(fs::read_to_string(dir.path().join("manager-lane-setup.challenge")).unwrap(), FIRST);
}

#[cfg(unix)]
#[test]
fn challenge_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    assert_eq!(fs::metadata(dir.path().join("manager-lane-setup.challenge")).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn startup_removes_leftover_challenge() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("manager-lane-setup.challenge");
    fs::write(&path, b"stale").unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    assert!(!path.exists());
    assert!(!state.take("stale", now()));
}

#[test]
fn take_before_expiry_accepts_and_removes_file() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    assert!(state.take(FIRST, now() + Duration::from_millis(9_999)));
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
    assert!(!state.take(FIRST, now() + Duration::from_millis(9_999)));
}

#[test]
fn take_at_ten_seconds_refuses_and_removes_file() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    assert!(!state.take(FIRST, now() + Duration::from_secs(10)));
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
}

#[test]
fn wrong_presentation_consumes_challenge() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    assert!(!state.take("wrong", now()));
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
    assert!(!state.take(FIRST, now()));
}

#[test]
fn missing_challenge_refuses_and_unlinks_by_name() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("manager-lane-setup.challenge");
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    fs::write(&path, "leftover").unwrap();
    assert!(!state.take("leftover", now()));
    assert!(!path.exists());
    assert!(!state.take("leftover", now()));
}

#[cfg(unix)]
#[test]
fn take_unlinks_symlink_without_removing_target() {
    use std::os::unix::fs::symlink;
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    let target = dir.path().join("target");
    let path = dir.path().join("manager-lane-setup.challenge");
    fs::write(&target, "keep").unwrap();
    symlink(&target, &path).unwrap();
    assert!(!state.take("keep", now()));
    assert!(fs::symlink_metadata(path).is_err());
    assert_eq!(fs::read_to_string(target).unwrap(), "keep");
}

#[test]
fn second_issue_invalidates_first() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    state.issue(now()).unwrap();
    assert_eq!(fs::read_to_string(dir.path().join("manager-lane-setup.challenge")).unwrap(), SECOND);
    assert!(!state.take(FIRST, now()));
}

#[test]
fn second_issue_accepts_new_value() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    state.issue(now()).unwrap();
    assert!(state.take(SECOND, now()));
}

#[test]
fn short_random_draw_refuses_without_writing() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), Arc::new(|_| vec![1; 31])).unwrap();
    assert!(state.issue(now()).is_err());
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
    assert!(!state.take(FIRST, now()));
}

#[test]
fn failed_write_refuses_without_holding_challenge() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    fs::remove_dir(dir.path()).unwrap();
    assert!(state.issue(now()).is_err());
    assert!(!state.take(FIRST, now()));
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
}

#[test]
fn debug_does_not_expose_challenge() {
    let dir = tempdir().unwrap();
    let state = SetupChallenge::new(dir.path(), random()).unwrap();
    state.issue(now()).unwrap();
    assert!(!format!("{state:?}").contains(FIRST));
}
