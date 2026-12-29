// codechi:test rit
//! Unit tests for `parse_botlink`.

use crate::cli::cli_test_support::p;
use crate::cli::{BotLinkSub, Command};

// MARK: - botlink subcommand

#[test]
fn botlink_ping_parses() {
    assert_eq!(
        p(&["botlink", "ping"]).unwrap(),
        Command::BotLink { sub: BotLinkSub::Ping, http: None, db: None }
    );
}

#[test]
fn botlink_list_parses() {
    assert_eq!(
        p(&["botlink", "list"]).unwrap(),
        Command::BotLink { sub: BotLinkSub::List, http: None, db: None }
    );
}

#[test]
fn botlink_ping_with_http_and_db() {
    assert_eq!(
        p(&["botlink", "ping", "--http", "http://127.0.0.1:9", "--db", "work"]).unwrap(),
        Command::BotLink {
            sub: BotLinkSub::Ping,
            http: Some("http://127.0.0.1:9".into()),
            db: Some("work".into()),
        }
    );
}

#[test]
fn botlink_ping_unknown_flag_is_usage_error() {
    assert!(p(&["botlink", "ping", "--unknown"]).is_err());
}

#[test]
fn botlink_list_unknown_flag_is_usage_error() {
    assert!(p(&["botlink", "list", "--bogus"]).is_err());
}

#[test]
fn botlink_bare_no_subcommand_is_usage_error() {
    assert!(p(&["botlink"]).is_err());
}

#[test]
fn botlink_help_flag_returns_help_for() {
    // Bare "botlink --help" returns the top-level botlink page.
    assert_eq!(p(&["botlink", "--help"]).unwrap(), Command::HelpFor("botlink"));
}

// MARK: - unknown subcommand with --help returns HelpFor("botlink")

#[test]
fn botlink_unknown_sub_with_help_returns_help_for_botlink() {
    // --help is honoured ahead of unknown-subcommand validation.
    assert_eq!(p(&["botlink", "install", "--help"]).unwrap(), Command::HelpFor("botlink"));
    assert_eq!(p(&["botlink", "install", "-h"]).unwrap(), Command::HelpFor("botlink"));
    // --help anywhere in the remaining tokens triggers help.
    assert_eq!(p(&["botlink", "frobnicate", "--db", "x", "--help"]).unwrap(), Command::HelpFor("botlink"));
}

#[test]
fn botlink_unknown_sub_without_help_is_usage_error() {
    // Unknown subcommand with no --help still errors (exit 64).
    let err = p(&["botlink", "install"]).unwrap_err();
    assert!(err.0.contains("install"), "error must name the bad subcommand");
}

// MARK: - per-subcommand --help returns scoped HelpFor

#[test]
fn botlink_ping_help_returns_scoped_help_for() {
    assert_eq!(p(&["botlink", "ping", "--help"]).unwrap(), Command::HelpFor("botlink ping"));
    assert_eq!(p(&["botlink", "ping", "-h"]).unwrap(), Command::HelpFor("botlink ping"));
}

#[test]
fn botlink_list_help_returns_scoped_help_for() {
    assert_eq!(p(&["botlink", "list", "--help"]).unwrap(), Command::HelpFor("botlink list"));
}
