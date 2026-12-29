// codechi:test zit
//! Unit tests for `parse_disable`.

use crate::cli::cli_test_support::p;
use crate::cli::Command;

#[test]
fn disable_harness_memory_parses() {
    assert_eq!(
        p(&["disable", "harness-memory"]).unwrap(),
        Command::Disable {
            feature: "harness-memory".into(),
            yes: false,
            restore_all: false,
            no_restore: false,
        }
    );
}

#[test]
fn disable_harness_memory_with_restore_all() {
    assert_eq!(
        p(&["disable", "harness-memory", "--yes", "--restore-all"]).unwrap(),
        Command::Disable {
            feature: "harness-memory".into(),
            yes: true,
            restore_all: true,
            no_restore: false,
        }
    );
}

#[test]
fn disable_harness_memory_with_no_restore() {
    assert_eq!(
        p(&["disable", "harness-memory", "--no-restore"]).unwrap(),
        Command::Disable {
            feature: "harness-memory".into(),
            yes: false,
            restore_all: false,
            no_restore: true,
        }
    );
}

#[test]
fn disable_restore_all_and_no_restore_mutually_exclusive() {
    assert!(p(&["disable", "harness-memory", "--restore-all", "--no-restore"]).is_err());
    assert!(p(&["disable", "harness-memory", "--no-restore", "--restore-all"]).is_err());
}

#[test]
fn disable_without_feature_is_usage_error() {
    assert!(p(&["disable"]).is_err());
}
