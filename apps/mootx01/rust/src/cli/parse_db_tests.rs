// codechi:test rit
//! Unit tests for `parse_db`.

use crate::cli::cli_test_support::p;
use crate::cli::{Command, DbCommand};

#[test]
fn db_mount_and_unmount_take_one_name() {
    assert_eq!(p(&["db", "mount", "lab"]).unwrap(), Command::Db(DbCommand::Mount { name: "lab".into() }));
    assert_eq!(p(&["db", "unmount", "lab"]).unwrap(), Command::Db(DbCommand::Unmount { name: "lab".into() }));
    assert!(p(&["db", "mount"]).is_err(), "db mount without a name is a usage error");
    assert!(p(&["db", "unmount", "lab", "extra"]).is_err(), "a second argument is a usage error");
}

#[test]
fn db_surface() {
    assert_eq!(p(&["db", "create", "work"]).unwrap(),
               Command::Db(DbCommand::Create { value: "work".into(), no_encrypt: false, no_sensitive_tiers: false }));
    // Same opt-out shape as install --no-encrypt: the two estate-creating
    // surfaces must not disagree about the default.
    assert_eq!(p(&["db", "create", "work", "--no-encrypt"]).unwrap(),
               Command::Db(DbCommand::Create { value: "work".into(), no_encrypt: true, no_sensitive_tiers: false }));
    assert_eq!(p(&["db", "create", "work", "--no-sensitive-tiers", "--no-encrypt"]).unwrap(),
               Command::Db(DbCommand::Create { value: "work".into(), no_encrypt: true, no_sensitive_tiers: true }));
    assert_eq!(p(&["db", "register", "/tmp/x/work"]).unwrap(),
               Command::Db(DbCommand::Register { value: "/tmp/x/work".into() }));
    assert_eq!(p(&["db", "unregister", "work"]).unwrap(),
               Command::Db(DbCommand::Unregister { name: "work".into() }));
    assert!(p(&["db", "create", "work", "--bogus"]).is_err());
    // A flag in the name position is help or an error, never an estate name.
    assert_eq!(p(&["db", "create", "--help"]).unwrap(), Command::HelpFor("db"));
    assert_eq!(p(&["db", "register", "-h"]).unwrap(), Command::HelpFor("db"));
    assert_eq!(p(&["db", "delete", "--help"]).unwrap(), Command::HelpFor("db"));
    assert!(p(&["db", "create", "--no-encrypt"]).is_err());
    assert_eq!(p(&["db", "list"]).unwrap(), Command::Db(DbCommand::List));
    assert_eq!(p(&["db", "open", "work"]).unwrap(),
               Command::Db(DbCommand::Open { name: "work".into() }));
    assert_eq!(p(&["db", "delete", "work", "-y"]).unwrap(),
               Command::Db(DbCommand::Delete { name: "work".into(), yes: true }));
    // --force and -f are not flags; the parser rejects both.
    assert!(p(&["db", "delete", "work", "-f"]).is_err());
    use aria_mcp::sensitivity_grant_ledger::SensitivityTier;
    assert_eq!(p(&["db", "set-password", "secret"]).unwrap(),
               Command::Db(DbCommand::SetPassword { tier: SensitivityTier::Secret }));
    assert_eq!(p(&["db", "set-password", "restricted"]).unwrap(),
               Command::Db(DbCommand::SetPassword { tier: SensitivityTier::Restricted }));
    assert!(p(&["db", "set-password", "private"]).is_err(), "the tier names are restricted and secret");
    assert!(p(&["db", "set-password"]).is_err());
    assert!(p(&["db", "set-password", "secret", "extra"]).is_err());
    assert_eq!(p(&["db", "set-password", "--help"]).unwrap(), Command::HelpFor("db"));
}

#[test]
fn db_requires_subcommand() {
    assert!(p(&["db"]).is_err());
}
