// codechi:test rit
//! Schema v1.1 subject field: the report's provided and debt counts.

use super::super::*;
use super::support::*;

#[test]
fn all_subjects_provided_report_counts() {
    let json = seed(
        r#"[{"id": "r1", "content": "content one.", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm", "subject": "Content one."},
              {"id": "r2", "content": "content two.", "event_time": "2026-01-02T00:00:00Z",
               "room": "rm", "subject": "Content two."}]"#,
        "[]",
        "[]",
    );
    let (coordinator, handle) = open_estate();
    let path_guard = temp_seed_file(&json);
    let path = path_guard.path();
    let report = {
        let mut bridge = JsonImportBridge::new(coordinator);
        bridge
            .import_seed_windowed(SeedImportRequest {
                seed_path: path,
                handle: &handle,
                default_wing: None,
                now: NOW,
                progress: None,
                mode: genius_locus_kit::EncodeSpeed::Foreground,
                window_size: 1000,
            })
            .expect("import")
    };
    assert_eq!(report.subjects_provided, 2, "both records had subjects");
    assert_eq!(report.subjects_debt, 0, "no debt");
}

#[test]
fn no_subjects_provided_report_counts() {
    let json = seed(
        r#"[{"id": "r1", "content": "content one.", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm"},
              {"id": "r2", "content": "content two.", "event_time": "2026-01-02T00:00:00Z",
               "room": "rm"}]"#,
        "[]",
        "[]",
    );
    let (coordinator, handle) = open_estate();
    let path_guard = temp_seed_file(&json);
    let path = path_guard.path();
    let report = {
        let mut bridge = JsonImportBridge::new(coordinator);
        bridge
            .import_seed_windowed(SeedImportRequest {
                seed_path: path,
                handle: &handle,
                default_wing: None,
                now: NOW,
                progress: None,
                mode: genius_locus_kit::EncodeSpeed::Foreground,
                window_size: 1000,
            })
            .expect("import")
    };
    assert_eq!(report.subjects_provided, 0, "no subjects in file");
    assert_eq!(report.subjects_debt, 2, "both records are debt");
}

#[test]
fn mixed_subjects_report_counts() {
    let json = seed(
        r#"[{"id": "r1", "content": "content one.", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm", "subject": "Content one."},
              {"id": "r2", "content": "content two.", "event_time": "2026-01-02T00:00:00Z",
               "room": "rm"},
              {"id": "r3", "content": "content three.", "event_time": "2026-01-03T00:00:00Z",
               "room": "rm", "subject": "Content three."}]"#,
        "[]",
        "[]",
    );
    let (coordinator, handle) = open_estate();
    let path_guard = temp_seed_file(&json);
    let path = path_guard.path();
    let report = {
        let mut bridge = JsonImportBridge::new(coordinator);
        bridge
            .import_seed_windowed(SeedImportRequest {
                seed_path: path,
                handle: &handle,
                default_wing: None,
                now: NOW,
                progress: None,
                mode: genius_locus_kit::EncodeSpeed::Foreground,
                window_size: 1000,
            })
            .expect("import")
    };
    assert_eq!(report.subjects_provided, 2);
    assert_eq!(report.subjects_debt, 1);
    assert_eq!(report.subjects_provided + report.subjects_debt, 3);
}
