// codechi:test zit
//! Unit tests for `parse_install`.

use crate::cli::cli_test_support::p;
use crate::cli::{Command, InstallDepthArg, Location};

#[test]
fn install_full_surface() {
    assert_eq!(
        p(&["install", "--target", "claude,cursor", "--location", "local",
            "--yes", "--no-permissions", "--no-mgr", "--no-daemon"]).unwrap(),
        Command::Install {
            target: Some(vec!["claude".into(), "cursor".into()]),
            location: Location::Local,
            yes: true,
            grant_permissions: false, // not passed → off by default
            no_permissions: true,
            no_mgr: true,
            no_daemon: true,
            vault_on: true, // default when neither --vault-on nor --vault-off is passed
            depth: None,    // default when --mode is not passed
            db: None,      // default when --reuse-db/--replace-db is not passed
            no_encrypt: false, // default when --no-encrypt is not passed
        }
    );
    // --grant-permissions flips the opt-in flag on.
    assert_eq!(
        p(&["install", "--grant-permissions"]).unwrap(),
        Command::Install {
            target: None,
            location: Location::Global,
            yes: false,
            grant_permissions: true,
            no_permissions: false,
            no_mgr: false,
            no_daemon: false,
            vault_on: true,
            depth: None,
            db: None,
            no_encrypt: false,
        }
    );
}

#[test]
fn install_mode_flag() {
    // §4.4: --mode parses the three depth values.
    for (flag, want) in [
        ("server", InstallDepthArg::Server),
        ("skills", InstallDepthArg::Skills),
        ("plugin", InstallDepthArg::Plugin),
    ] {
        assert_eq!(
            p(&["install", "--mode", flag]).unwrap(),
            Command::Install {
                target: None,
                location: Location::Global,
                yes: false,
                grant_permissions: false,
                no_permissions: false,
                no_mgr: false,
                no_daemon: false,
                vault_on: true,
                depth: Some(want),
                db: None,
                no_encrypt: false,
            }
        );
    }
    // No --mode → depth None (the command prompts or defaults to plugin).
    assert!(matches!(
        p(&["install"]).unwrap(),
        Command::Install { depth: None, .. }
    ));
    // Unrecognised value is a usage error.
    assert!(p(&["install", "--mode", "bogus"]).is_err());
}

#[test]
fn install_vault_flags() {
    // --vault-off disables vault
    assert_eq!(
        p(&["install", "--vault-off"]).unwrap(),
        Command::Install {
            target: None,
            location: Location::Global,
            yes: false,
            grant_permissions: false,
            no_permissions: false,
            no_mgr: false,
            no_daemon: false,
            vault_on: false,
            depth: None,
            db: None,
            no_encrypt: false,
        }
    );
    // --vault-on is explicit opt-in to the default
    assert_eq!(
        p(&["install", "--vault-on"]).unwrap(),
        Command::Install {
            target: None,
            location: Location::Global,
            yes: false,
            grant_permissions: false,
            no_permissions: false,
            no_mgr: false,
            no_daemon: false,
            vault_on: true,
            depth: None,
            db: None,
            no_encrypt: false,
        }
    );
    // default (neither flag) is vault-on
    assert_eq!(
        p(&["install"]).unwrap(),
        Command::Install {
            target: None,
            location: Location::Global,
            yes: false,
            grant_permissions: false,
            no_permissions: false,
            no_mgr: false,
            no_daemon: false,
            vault_on: true,
            depth: None,
            db: None,
            no_encrypt: false,
        }
    );
}

#[test]
fn install_no_encrypt_flag() {
    // --no-encrypt flips the opt-out on; absent, encrypted is the default.
    assert!(matches!(
        p(&["install", "--no-encrypt"]).unwrap(),
        Command::Install { no_encrypt: true, .. }
    ));
    assert!(matches!(
        p(&["install"]).unwrap(),
        Command::Install { no_encrypt: false, .. }
    ));
}
