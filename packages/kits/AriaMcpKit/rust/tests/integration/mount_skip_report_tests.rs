//! A serve with skipped mounts hands the installed reporter a typed
//! `MountSkipReport` for each: its `line` is the stderr skip line (printed
//! first), and `reason`, `estate_uuid` and `marker` are the expected ones; the
//! skipped mount writes no marker.
//!
//! Runs a real `run_mounted` in a child process (`serve_mount_skip_tests`'s
//! case `typed-skip-report`) whose reporter (in `mount_skip_report_support.rs`)
//! prints each report as `REPORT <json>` on stderr; the parent compares those
//! with the skip lines.

use serde_json::{json, Value};

use crate::scratch::ScratchDir;
use crate::serve_mount_skip_tests::{Outcome, ServeChild};

#[test]
fn skipped_mount_reports_include_the_marker_and_identity() {
    let home = ScratchDir::new("typed-mount-skip");
    let mut child = ServeChild::spawn("typed-skip-report", &home, true);
    assert!(matches!(child.first_outcome(), Outcome::Listening(_)), "stderr:\n{}", child.stderr_text());
    let skips = child.skip_lines();
    let reports: Vec<(usize, Value)> = child.stderr.iter().enumerate().filter_map(|(index, line)| {
        line.strip_prefix("REPORT ").map(|text| (index, serde_json::from_str(text).expect("report JSON")))
    }).collect();
    let rows = [
        ("repeat", "ServedDirectory", Some(child.fixture("default").to_string()), "a.pid"),
        ("failing", "OpenFailed", None, "b.pid"),
        ("repeat-alpha", "ServedDirectory", Some(child.fixture("alpha").to_string()), "c.pid"),
        #[cfg(unix)]
        ("linked", "ServedFile", Some(child.fixture("default").to_string()), "d.pid"),
    ];
    assert_eq!(skips.len(), rows.len(), "stderr:\n{}", child.stderr_text());
    assert_eq!(reports.len(), rows.len(), "stderr:\n{}", child.stderr_text());
    for (index, (name, reason, estate_uuid, marker)) in rows.into_iter().enumerate() {
        let marker = home.join(marker);
        assert!(skips[index].starts_with(&format!("mootx01 serve: mount '{name}' skipped: ")));
        assert_eq!(reports[index].1, json!({
            "line": skips[index], "reason": reason, "estate_uuid": estate_uuid, "marker": marker,
        }), "case {name}; stderr:\n{}", child.stderr_text());
        assert!(child.stderr[..reports[index].0].contains(&skips[index]), "case {name}: skip line precedes report");
        assert!(!marker.exists(), "skipped mount {name} wrote a marker");
    }
}
