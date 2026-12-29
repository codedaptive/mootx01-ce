// codechi:test rit
use std::path::PathBuf;

use aria_mcp::runtime::{MountSkipReason, MountSkipReport};

use crate::core::platform_log::Level;

#[test]
fn runtime_skip_reporter_keeps_the_report_and_logs_its_line() {
    let report = MountSkipReport {
        line: "mount alpha skipped: open failed".into(),
        estate_uuid: None,
        marker: Some(PathBuf::from("/m/skipped/estate.pid")),
        reason: MountSkipReason::OpenFailed,
    };
    let mut kept = Vec::new();
    let mut logged = Vec::new();
    super::report_runtime_skipped_mount_with(
        &report,
        &[],
        &mut |report| kept.push(report.clone()),
        &mut |level, text| logged.push((level, text.to_string())),
    );
    assert_eq!(
        kept,
        vec![MountSkipReport {
            line: "mount alpha skipped: open failed".into(),
            estate_uuid: None,
            marker: Some(PathBuf::from("/m/skipped/estate.pid")),
            reason: MountSkipReason::OpenFailed,
        }]
    );
    assert_eq!(logged, vec![(Level::Warning, "mount alpha skipped: open failed".to_string())]);
}
