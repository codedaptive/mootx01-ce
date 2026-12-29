use std::collections::BTreeSet;
use std::fs;

use mootx01_cli::commands::converge_debt_ledger::ConvergeDebtLedger;
use mootx01_cli::commands::converge_debt_recording::ConvergeDebtRecording;

#[test]
fn record_replace_and_clear() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = ConvergeDebtLedger::new(dir.path());
    assert_eq!(ledger.file, dir.path().join("upgrade-owed.json"));
    assert_eq!(ledger.owed("first").unwrap(), BTreeSet::new());
    ledger.clear("absent").unwrap();
    assert!(!ledger.file.exists());

    ledger.record("first", &BTreeSet::from(["x".into(), "y".into()])).unwrap();
    assert_eq!(ledger.owed("first").unwrap(), BTreeSet::from(["x".into(), "y".into()]));
    ledger.record("second", &BTreeSet::from(["z".into()])).unwrap();
    ledger.record("first", &BTreeSet::from(["new".into()])).unwrap();
    assert_eq!(ledger.owed("first").unwrap(), BTreeSet::from(["new".into()]));
    assert_eq!(ledger.owed("second").unwrap(), BTreeSet::from(["z".into()]));
    let names: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["upgrade-owed.json"]);
    assert_eq!(fs::read(&ledger.file).unwrap(), br#"{"owed":{"first":["new"],"second":["z"]},"version":1}"#);

    ledger.clear("first").unwrap();
    assert_eq!(ledger.owed("first").unwrap(), BTreeSet::new());
    assert_eq!(ledger.owed("second").unwrap(), BTreeSet::from(["z".into()]));
    ledger.clear("second").unwrap();
    assert!(!ledger.file.exists());
}

#[test]
fn malformed_file_can_be_replaced_or_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = ConvergeDebtLedger::new(dir.path());
    fs::write(&ledger.file, b"invalid").unwrap();
    assert!(ledger.owed("step").is_err());
    ledger.record("step", &BTreeSet::from(["retry".into()])).unwrap();
    assert_eq!(fs::read(&ledger.file).unwrap(), br#"{"owed":{"step":["retry"]},"version":1}"#);
    fs::write(&ledger.file, b"invalid").unwrap();
    ledger.clear("step").unwrap();
    assert!(!ledger.file.exists());
}

#[cfg(unix)]
#[test]
fn unreadable_file_is_unreadable_not_absent() {
    use std::os::unix::fs::PermissionsExt;

    // A directory in place of the ledger needs no permission bits, so check it before the root guard.
    {
        let dir = tempfile::tempdir().unwrap();
        let ledger = ConvergeDebtLedger::new(dir.path());
        fs::create_dir(&ledger.file).unwrap();
        assert_eq!(
            ledger.owed("step").expect_err("a directory in place of the ledger must be unreadable, not absent"),
            "upgrade-owed.json is unreadable: Is a directory"
        );
    }

    // SAFETY: geteuid has no preconditions; root reads a mode-0000 file regardless.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: root reads a mode-0000 file, so the unreadable case cannot be set up");
        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let ledger = ConvergeDebtLedger::new(dir.path());
    fs::write(&ledger.file, b"existing").unwrap();
    fs::set_permissions(&ledger.file, fs::Permissions::from_mode(0)).unwrap();
    assert_eq!(
        ledger.owed("step").expect_err("a file without read permission must be unreadable, not absent"),
        "upgrade-owed.json is unreadable: Permission denied"
    );
    ledger.record("step", &BTreeSet::from(["retry".into()])).unwrap();
    assert_eq!(fs::read(&ledger.file).unwrap(), br#"{"owed":{"step":["retry"]},"version":1}"#);
    fs::set_permissions(&ledger.file, fs::Permissions::from_mode(0)).unwrap();
    ledger.clear("step").unwrap();
    assert!(!ledger.file.exists());
}
