// codechi:test rit
use std::path::PathBuf;

use aria_mcp::runtime::{MountSkipReason, MountSkipReport};

#[test]
fn keep_marker_keeps_the_report_marker() {
    let cases = [
        ("open failed with marker", Some("/keep-marker-test/skipped/estate.pid"), MountSkipReason::OpenFailed, 1),
        ("served directory with marker", Some("/keep-marker-test/served/estate.pid"), MountSkipReason::ServedDirectory, 1),
        ("no marker", None, MountSkipReason::OpenFailed, 0),
    ];
    for (name, marker, reason, grows_by) in cases {
        let before = super::kept_markers().len();
        super::keep_marker(&MountSkipReport {
            line: "skipped mount".into(),
            estate_uuid: None,
            marker: marker.map(PathBuf::from),
            reason,
        });
        let after = super::kept_markers();
        assert_eq!(after.len(), before + grows_by, "{name}");
        if let Some(marker) = marker {
            assert_eq!(after.last(), Some(&PathBuf::from(marker)), "{name}");
        }
    }
}
