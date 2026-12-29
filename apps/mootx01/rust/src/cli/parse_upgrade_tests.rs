// codechi:test zit
//! Unit tests for `parse_upgrade`.

use crate::cli::cli_test_support::p;
use crate::cli::Command;

#[test]
fn upgrade_flags() {
    assert_eq!(
        p(&["upgrade", "--check"]).unwrap(),
        Command::Upgrade {
            from: None,
            db: None,
            check: true,
            yes: false,
            no_restart: false,
            converge_only: false,
            backfill_only: false,
        }
    );
}

/// `--converge-only` is internal (absent from `upgrade --help`) but must
/// still parse: the upgrade re-executes the installed binary with it.
#[test]
fn upgrade_converge_only_parses() {
    assert_eq!(
        p(&["upgrade", "--converge-only", "--yes"]).unwrap(),
        Command::Upgrade {
            from: None,
            db: None,
            check: false,
            yes: true,
            no_restart: false,
            converge_only: true,
            backfill_only: false,
        }
    );
}

#[test]
fn upgrade_backfill_only_parses() {
    assert_eq!(
        p(&["upgrade", "--backfill-only"]).unwrap(),
        Command::Upgrade {
            from: None,
            db: None,
            check: false,
            yes: false,
            no_restart: false,
            converge_only: false,
            backfill_only: true,
        }
    );
    // Unknown flags still rejected.
    assert!(p(&["upgrade", "--backfill-only", "--unknown"]).is_err());
}
