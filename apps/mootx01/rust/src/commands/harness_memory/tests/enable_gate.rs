// codechi:test zit
use super::super::apply_settings::apply_settings;
use super::super::decide_enable::decide_enable;
use super::super::enable_decision::EnableDecision;
use super::super::*;
use super::support::{settings_backups, OLD_BYTES, SWIFT_SUMMARY_FOR_H_HOOK};

#[test]
fn decide_enable_rows() {
    let settings = json!({"theme": "dark"});
    let rows: [(&str, Result<Value, String>, bool, &str, Result<EnableDecision, String>); 4] = [
        ("read fails", Err("parse settings.json: bad".into()), false, "y\n", Err("parse settings.json: bad".into())),
        ("declined", Ok(settings.clone()), false, "n\n", Ok(EnableDecision::Cancelled)),
        ("accepted", Ok(settings.clone()), false, "y\n", Ok(EnableDecision::Proceed(settings.clone()))),
        ("--yes", Ok(settings.clone()), true, "", Ok(EnableDecision::Proceed(settings.clone()))),
    ];
    for (label, read, yes, answer, expected) in rows {
        let mut input = answer.as_bytes();
        let mut out = Vec::new();
        let decision = decide_enable(
            || read,
            yes,
            Path::new("/h/hook.sh"),
            &mut input,
            &mut out,
        );
        let printed = String::from_utf8(out).unwrap();
        assert_eq!(decision, expected, "row {label}");
        match label {
            "read fails" => assert!(printed.is_empty(), "row {label}: {printed}"),
            "declined" => {
                assert!(printed.contains("Proceed? [y/N] "), "row {label}: {printed}");
                assert!(printed.ends_with("Cancelled — no changes made.\n"), "row {label}: {printed}");
            }
            "--yes" => assert_eq!(printed, SWIFT_SUMMARY_FOR_H_HOOK, "row {label}"),
            _ => assert!(printed.contains("Proceed? [y/N] "), "row {label}: {printed}"),
        }
    }
}

#[test]
fn apply_settings_rows() {
    let current = json!({"theme": "dark"});
    let updated = json!({"theme": "dark", "autoMemoryEnabled": false});
    let rows: [(&str, bool, &Value, bool, usize); 3] = [
        ("unchanged", true, &current, false, 0),
        ("changed", true, &updated, true, 1),
        ("changed, no file", false, &updated, true, 0),
    ];
    for (label, file_exists, target, expected, copies) in rows {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        if file_exists {
            fs::write(&path, OLD_BYTES).unwrap();
        }
        let result = apply_settings(&path, &current, target);
        assert_eq!(result, Ok(expected), "row {label}");
        let backups = settings_backups(dir.path());
        assert_eq!(backups.len(), copies, "row {label}: {backups:?}");
        for backup in &backups {
            assert_eq!(fs::read(backup).unwrap(), OLD_BYTES, "row {label}");
        }
        if expected {
            assert_eq!(read_settings(&path).unwrap(), updated, "row {label}");
        } else {
            assert_eq!(fs::read(&path).unwrap(), OLD_BYTES, "row {label}");
        }
    }
}
