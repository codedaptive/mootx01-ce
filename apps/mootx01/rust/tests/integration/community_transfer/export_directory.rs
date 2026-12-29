//! Export jobs recheck their granted directory after planning.
//!
//! Integration group: the directory and job sidecar use the real filesystem.

use std::sync::Arc;

use mootx01_cli::test_support::community::transfer::{body, exported_plan, job, no_commit, InlineRunner, Scratch};
use serde_json::json;

#[test]
fn removed_directory_revokes_export_permission() {
    let s = Scratch::new();
    let c = s.coordinator(Arc::new(InlineRunner));
    let plan = exported_plan(&s, &c);
    std::fs::remove_dir_all(s.target.path()).unwrap();

    let id = job(&c.export_execute(&plan));
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({"state":"failed","reason":"permission-revoked"}), "removed");
    assert_eq!(s.sidecar(&id)["stateKind"], "failed", "removed");
    assert_eq!(s.sidecar(&id)["failedReason"], "permission-revoked", "removed");
    no_commit(&s);
    assert!(!s.target.path().exists(), "removed directory must remain absent");
}

#[test]
fn regular_file_revokes_export_permission() {
    let s = Scratch::new();
    let c = s.coordinator(Arc::new(InlineRunner));
    let plan = exported_plan(&s, &c);
    std::fs::remove_dir_all(s.target.path()).unwrap();
    std::fs::write(s.target.path(), b"keep this file").unwrap();

    let id = job(&c.export_execute(&plan));
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({"state":"failed","reason":"permission-revoked"}), "regular file");
    assert_eq!(s.sidecar(&id)["stateKind"], "failed", "regular file");
    assert_eq!(s.sidecar(&id)["failedReason"], "permission-revoked", "regular file");
    no_commit(&s);
    assert_eq!(std::fs::read(s.target.path()).unwrap(), b"keep this file", "regular file");
}

// Windows symlink creation requires privileges not available to every test runner.
#[cfg(unix)]
#[test]
fn symlinked_directory_revokes_export_permission() {
    let s = Scratch::new();
    let c = s.coordinator(Arc::new(InlineRunner));
    let plan = exported_plan(&s, &c);
    let destination = tempfile::tempdir().unwrap();
    std::fs::remove_dir_all(s.target.path()).unwrap();
    std::os::unix::fs::symlink(destination.path(), s.target.path()).unwrap();

    let id = job(&c.export_execute(&plan));
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({"state":"failed","reason":"permission-revoked"}), "symlinked");
    assert_eq!(s.sidecar(&id)["stateKind"], "failed", "symlinked");
    assert_eq!(s.sidecar(&id)["failedReason"], "permission-revoked", "symlinked");
    no_commit(&s);
}
