// codechi:test zit
//! `report_mount_skip` hands the installed reporter the report it was given,
//! all four fields, and a later `install_mount_skip_reporter` replaces an
//! earlier one.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use super::install_mount_skip_reporter::report_mount_skip;
use super::{install_mount_skip_reporter, MountSkipReason, MountSkipReport};

static FIRST: Mutex<Vec<MountSkipReport>> = Mutex::new(Vec::new());
static SECOND: Mutex<Vec<MountSkipReport>> = Mutex::new(Vec::new());

fn record_first(report: &MountSkipReport) {
    FIRST.lock().unwrap_or_else(PoisonError::into_inner).push(report.clone());
}

fn record_second(report: &MountSkipReport) {
    SECOND.lock().unwrap_or_else(PoisonError::into_inner).push(report.clone());
}

fn taken(slot: &Mutex<Vec<MountSkipReport>>) -> Vec<MountSkipReport> {
    std::mem::take(&mut *slot.lock().unwrap_or_else(PoisonError::into_inner))
}

#[test]
fn report_mount_skip_hands_the_installed_reporter_the_report() {
    let rows = [
        (
            "served directory, marker",
            MountSkipReport {
                line: "mootx01 serve: mount 'a' skipped: the estate directory /e/a is already served; an estate is served once; run `mootx01 db unmount a`.".into(),
                estate_uuid: Some(uuid::Uuid::from_u128(0x1111_2222_3333_4444_5555_6666_7777_8888)),
                marker: Some(PathBuf::from("/e/a.pid")),
                reason: MountSkipReason::ServedDirectory,
            },
        ),
        (
            "served file, no marker",
            MountSkipReport {
                line: "mootx01 serve: mount 'b' skipped: the estate file /e/b/estate.sqlite is already served; an estate is served once; run `mootx01 db unmount b`.".into(),
                estate_uuid: Some(uuid::Uuid::from_u128(0x9)),
                marker: None,
                reason: MountSkipReason::ServedFile,
            },
        ),
        (
            "open failed, no uuid",
            MountSkipReport {
                line: "mootx01 serve: mount '#1 host=***' skipped: open failed; remove `--mount #1 host=***` from the command.".into(),
                estate_uuid: None,
                marker: Some(PathBuf::from("/e/c.pid")),
                reason: MountSkipReason::OpenFailed,
            },
        ),
    ];

    // The install is process-wide; this is the only test in the crate that
    // installs one, so the rows run in order against known slots.
    install_mount_skip_reporter(record_first);
    for (case, report) in &rows {
        report_mount_skip(report);
        assert_eq!(taken(&FIRST), vec![report.clone()], "case {case}");
    }

    install_mount_skip_reporter(record_second);
    let (case, report) = &rows[0];
    report_mount_skip(report);
    assert_eq!(taken(&FIRST), Vec::<MountSkipReport>::new(), "case {case}: the replaced reporter got a report");
    assert_eq!(taken(&SECOND), vec![report.clone()], "case {case}: the later reporter");
}
