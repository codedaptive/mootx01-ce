//! Child-side support for `mount_skip_report_tests`: the reporter and the
//! fixtures that `serve_mount_skip_tests`'s case `typed-skip-report` installs
//! and serves.

use std::path::Path;

use aria_mcp::estate_host::EstatePidMarker;
use aria_mcp::runtime::{EstateMountSpec, MountSkipReport};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;
use serde_json::json;

use crate::serve_mount_skip_tests::{current_estate, failing, plaintext, record_in, recorded};

/// The child's reporter: prints the report's four fields as `REPORT <json>`.
pub(crate) fn report_skip(report: &MountSkipReport) {
    eprintln!("REPORT {}", json!({
        "line": report.line,
        "reason": format!("{:?}", report.reason),
        "estate_uuid": report.estate_uuid.map(|id| id.to_string()),
        "marker": report.marker,
    }));
}

/// A default and an admitted mount `alpha`, then four skips in order: a repeat of
/// the default's directory, a failing open, a repeat of `alpha`'s directory and,
/// on Unix, a hard link to the default's estate file.
pub(crate) fn fixtures(root: &Path) -> (RuntimeEstate, Vec<EstateMountSpec>) {
    let default = record_in(root, "home");
    let alpha = record_in(root, "alpha");
    let repeated = EstateRecord::new("repeat", &default.directory);
    let repeated_alpha = EstateRecord::new("repeat-alpha", &alpha.directory);
    let failing_record = record_in(root, "failing");
    current_estate(&default, "default");
    current_estate(&alpha, "alpha");
    let mut repeat_mount = recorded(plaintext(&repeated), "repeat");
    repeat_mount.marker = Some(EstatePidMarker { path: root.join("a.pid"), contents: "a".into() });
    let mut failing_mount = recorded(failing(&failing_record), "failing");
    failing_mount.marker = Some(EstatePidMarker { path: root.join("b.pid"), contents: "b".into() });
    let mut repeat_alpha_mount = recorded(plaintext(&repeated_alpha), "repeat-alpha");
    repeat_alpha_mount.marker = Some(EstatePidMarker { path: root.join("c.pid"), contents: "c".into() });
    #[cfg(unix)]
    let file_mount = {
        let linked = record_in(root, "linked");
        std::fs::create_dir_all(&linked.directory).expect("linked estate directory");
        std::fs::hard_link(default.database_path(), linked.database_path()).expect("hard link to default estate file");
        let mut mount = recorded(plaintext(&linked), "linked");
        mount.marker = Some(EstatePidMarker { path: root.join("d.pid"), contents: "d".into() });
        mount
    };
    (plaintext(&default), vec![
        recorded(plaintext(&alpha), "alpha"), repeat_mount, failing_mount, repeat_alpha_mount,
        #[cfg(unix)]
        file_mount,
    ])
}
