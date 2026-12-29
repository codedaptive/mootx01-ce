// codechi:test zit
//! Unit tests for `parse_unlock`.

use crate::cli::cli_test_support::p;
use crate::cli::Command;

// out-of-band sensitivity grants: unlock

#[test]
fn unlock_private_parses() {
    assert_eq!(
        p(&["unlock", "private"]).unwrap(),
        Command::Unlock { tier: "private".into() }
    );
}

#[test]
fn unlock_secret_parses() {
    assert_eq!(
        p(&["unlock", "secret"]).unwrap(),
        Command::Unlock { tier: "secret".into() }
    );
}

#[test]
fn unlock_db_flag_rejected() {
    // --db has no spec entry for unlock; the parser must reject it.
    assert!(p(&["unlock", "private", "--db", "work"]).is_err());
}

#[test]
fn unlock_restricted_alias_normalises() {
    // "restricted" is the internal name; the CLI also accepts it.
    assert_eq!(
        p(&["unlock", "restricted"]).unwrap(),
        Command::Unlock { tier: "restricted".into() }
    );
}

#[test]
fn unlock_unknown_tier_is_usage_error() {
    assert!(p(&["unlock", "public"]).is_err());
}

#[test]
fn unlock_no_tier_is_usage_error() {
    assert!(p(&["unlock"]).is_err());
}
