use moot_mgr::manager_cli::{self, ManagerCommand};

use super::support::{started_manager, NOW};

// ───────────────────────────── CLI dispatch ────────────────────────────────

#[test]
fn cli_run_dispatches_against_manager() {
    let mut m = started_manager();
    let out = manager_cli::run(&ManagerCommand::MonitoringOn, &mut m, NOW).unwrap();
    assert_eq!(out, "monitoring: ON");
    let out = manager_cli::run(&ManagerCommand::MonitoringStatus, &mut m, NOW).unwrap();
    assert_eq!(out, "monitoring: ON");
    let out = manager_cli::run(&ManagerCommand::RetentionRun, &mut m, NOW).unwrap();
    assert!(out.starts_with("retention: rolled off"));
    let out = manager_cli::run(&ManagerCommand::Status, &mut m, NOW).unwrap();
    assert!(out.contains("moot-mgr status"));
    m.stop();
}
