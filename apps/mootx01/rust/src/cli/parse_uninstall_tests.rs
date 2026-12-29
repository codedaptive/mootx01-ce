// codechi:test zit
//! Unit tests for `parse_uninstall`.

use crate::cli::cli_test_support::p;
use crate::cli::{Command, Location};

#[test]
fn uninstall_location_flag() {
    assert_eq!(
        p(&[
            "uninstall",
            "--target",
            "claude-code",
            "--location",
            "local",
            "--yes"
        ])
        .unwrap(),
        Command::Uninstall {
            target: Some(vec!["claude-code".into()]),
            location: Some(Location::Local),
            yes: true,
            purge: false,
        }
    );
    assert!(p(&["uninstall", "--location", "bogus"]).is_err());
}
