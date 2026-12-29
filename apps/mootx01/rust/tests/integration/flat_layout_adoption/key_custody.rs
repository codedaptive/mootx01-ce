// codechi:test zit
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use mootx01_cli::test_support::commands::FlatLayoutStepOutcome;
use mootx01_cli::test_support::{ScratchDir, CONFIGURATION_TEST_LOCK};

use super::support::{assert_files, expected_line, pre_catalog_steps_in, step_in, FLAT_KEY, OTHER_KEY};

#[test]
fn an_unreadable_flat_key_is_the_owner_error_with_the_resume_and_retry_advice() {
    let _lock = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let root = ScratchDir::new("flat-layout-step-key");
    fs::create_dir_all(root.path()).unwrap();
    fs::write(root.join("db.key"), FLAT_KEY).unwrap();
    fs::set_permissions(root.join("db.key"), fs::Permissions::from_mode(0o000)).unwrap();
    let (printed, result) = step_in(
        &root,
        &[("estate.sqlite", Some(b"flat")), ("databases/default/db.key", Some(OTHER_KEY))],
    );
    assert_eq!(
        printed,
        expected_line(&root, "  ✗ estate layout migration failed: the flat layout move failed at <flat key>: Permission denied (os error 13)\n    Completed moves remain in place. Run the command again to resume.")
    );
    assert_eq!(result, FlatLayoutStepOutcome::OwnerError);
    assert_eq!(
        pre_catalog_steps_in(&root, &[]),
        Some(Err(expected_line(&root, "upgrade estate step flat-layout-adoption failed: the flat layout move failed at <flat key>: Permission denied (os error 13). Run `mootx01 upgrade` to retry.")))
    );
    assert_files(
        &root,
        &[
            ("estate.sqlite", Some(b"flat")),
            ("databases/default/db.key", Some(OTHER_KEY)),
            ("databases/default/estate.sqlite", None),
        ],
        "unreadable flat key",
    );
}
